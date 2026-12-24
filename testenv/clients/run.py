#!/usr/bin/env python3
"""Real IRC clients through xBNC to a real IRC server.

  testenv/clients/run.py XBNCD IRCD_PORT [client ...]

Clients: irssi, weechat, epic5 (the BitchX family), hexchat (under xvfb) and
mirc (what mIRC sends, line by line: it only runs on Windows). Needs irssi,
weechat-headless, epic5, hexchat, xvfb and tmux, and an IRC server on
127.0.0.1:IRCD_PORT. Used by the "clients" job of the CI.

Starts xbncd with one network (127.0.0.1:IRCD_PORT), a TCP tap that records
every line between each client and xBNC, and a helper user "bob" connected
to the server directly. Each client connects through the tap, joins #xbnc,
sends a message and reads bob's. The checks: the greeting is the server's
own (as bob got it), the channel arrives with its topic and users, messages
go both ways and xBNC causes no error reply. Exits 1 if any check fails.
"""
import os, re, shutil, socket, subprocess, sys, threading, time

XBNCD, IRCD_PORT = sys.argv[1], int(sys.argv[2])
CLIENTS = sys.argv[3:] or ["irssi", "weechat", "epic5", "hexchat", "mirc"]
BASE = "/tmp/xbnc-clients"
PASSWORD = "Client-test-pass-1"
BNC_PORT, TAP_PORT = 17668, 17700
shutil.rmtree(BASE, ignore_errors=True)
os.makedirs(BASE)

# --- xBNC ------------------------------------------------------------------
D = f"{BASE}/xbnc"
os.makedirs(D)
open(f"{D}/xbnc.toml", "w").write(f'''hostname = "bnc.example.org"
secret_key_file = "{D}/secret.key"
[database]
path = "{D}/xbnc.db"
[[listen]]
address = "127.0.0.1:{BNC_PORT}"
lan_only = true
[web]
address = "127.0.0.1:18081"
''')
env = dict(os.environ, XBNC_CONFIG=f"{D}/xbnc.toml", XBNC_PASSWORD=PASSWORD)
def cli(*a):
    r = subprocess.run([XBNCD, *a], env=env, capture_output=True, text=True)
    assert r.returncode == 0, r.stderr
cli("init"); cli("user", "add", "--admin", "y2k")
cli("network", "add", "--host", "127.0.0.1", "--port", str(IRCD_PORT), "--no-tls",
    "--nick", "y2k", "y2k", "example")
bnc = subprocess.Popen([XBNCD, "run"], env=env, stdout=open(f"{D}/log", "w"),
                       stderr=subprocess.STDOUT)
time.sleep(4)

# --- tap -------------------------------------------------------------------
current = {"name": "none"}
def tap():
    srv = socket.socket(); srv.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
    srv.bind(("127.0.0.1", TAP_PORT)); srv.listen(8)
    while True:
        c, _ = srv.accept()
        up = socket.create_connection(("127.0.0.1", BNC_PORT))
        log = open(f"{BASE}/{current['name']}.raw", "a")
        lock = threading.Lock()
        def pipe(a, b, mark):
            buf = b""
            while True:
                try:
                    d = a.recv(65536)
                except OSError:
                    break
                if not d:
                    break
                try:
                    b.sendall(d)
                except OSError:
                    break
                buf += d
                while b"\n" in buf:
                    l, buf = buf.split(b"\n", 1)
                    with lock:
                        log.write(f"{mark} {l.decode('utf-8', 'replace').rstrip()}\n"); log.flush()
            for s in (a, b):
                try: s.shutdown(socket.SHUT_RDWR)
                except OSError: pass
        threading.Thread(target=pipe, args=(c, up, ">"), daemon=True).start()
        threading.Thread(target=pipe, args=(up, c, "<"), daemon=True).start()
threading.Thread(target=tap, daemon=True).start()

# --- bob, directly on the server --------------------------------------------
class Bob:
    def __init__(s):
        s.s = socket.create_connection(("127.0.0.1", IRCD_PORT), timeout=0.3); s.buf = b""; s.seen = []
        s.send("NICK bob"); s.send("USER bob 0 * :Bob"); s.read(3)
        # The greeting a direct client gets, to compare with the clients'.
        s.server = next(l.split()[0][1:] for l in s.seen if l.split()[1:2] == ["001"])
        # (the last parameter may come with or without ':', which is the same)
        s.myinfo = next(" ".join(l.split()[3:]).replace(" :", " ") for l in s.seen if l.split()[1:2] == ["004"])
        s.send("JOIN #xbnc"); s.read(1)
        # Ops are not given to channel creators on the test server: set the
        # topic as an IRC operator (oper block "root" of the test config).
        s.send("OPER root rootpass"); s.read(1)
        s.send("TOPIC #xbnc :Test channel for IRC clients")
        s.send("SATOPIC #xbnc :Test channel for IRC clients"); s.read(1)
    def send(s, l): s.s.sendall((l + "\r\n").encode())
    def read(s, secs):
        end = time.time() + secs
        while time.time() < end:
            try:
                d = s.s.recv(65536)
                if not d: break
                s.buf += d
            except socket.timeout:
                pass
            while b"\r\n" in s.buf:
                l, s.buf = s.buf.split(b"\r\n", 1); l = l.decode("utf-8", "replace")
                if l.startswith("PING"): s.send("PONG" + l[4:])
                s.seen.append(l)
bob = Bob()

# --- clients ---------------------------------------------------------------
LOGIN = lambda dev: f"y2k/example@{dev}"
def tmux(name, cmd):
    subprocess.run(["tmux", "kill-session", "-t", name], capture_output=True)
    subprocess.run(["tmux", "new-session", "-d", "-s", name, "-x", "200", "-y", "50", cmd], check=True)
def keys(name, *lines):
    for l in lines:
        subprocess.run(["tmux", "send-keys", "-t", name, "-l", l]); subprocess.run(["tmux", "send-keys", "-t", name, "Enter"])
        time.sleep(1.5)

def run_irssi():
    h = f"{BASE}/irssi-home"; os.makedirs(h)
    tmux("irssi", f"TERM=xterm irssi --home={h} -n y2k -c 127.0.0.1 -p {TAP_PORT} -w '{LOGIN('irssi')}:{PASSWORD}'")
    time.sleep(6)
    keys("irssi", "/join #xbnc", "/msg #xbnc hello from irssi")
    time.sleep(4); keys("irssi", "/quit")

def run_weechat():
    h = f"{BASE}/weechat-home"; os.makedirs(h)
    cmds = ";".join([
        f"/server add xb 127.0.0.1/{TAP_PORT} -notls -password={LOGIN('weechat')}:{PASSWORD} -nicks=y2k",
        "/set irc.server.xb.capabilities *",
        "/set typing.look.enabled_self on",
        "/connect xb",
        "/wait 6 /join -server xb #xbnc",
        "/wait 9 /msg -server xb #xbnc hello from weechat",
        "/wait 16 /quit",
    ])
    subprocess.run(["timeout", "40", "weechat-headless", "--dir", h, "--run-command", cmds],
                   capture_output=True)

def run_epic5():
    # EPIC5 separates server fields with ':': the login goes in USER (-z),
    # the bare password in the server's password field.
    tmux("epic5", f"TERM=xterm HOME={BASE} epic5 -q -z {LOGIN('epic5')} y2k 127.0.0.1:{TAP_PORT}:{PASSWORD}")
    time.sleep(7)
    keys("epic5", "/join #xbnc", "/msg #xbnc hello from epic5")
    time.sleep(4); keys("epic5", "/quit")

def run_hexchat():
    # HexChat without a screen (xvfb): a network with the server password
    # (login method 7, /PASS) and commands run after connecting.
    h = f"{BASE}/hexchat-home"; os.makedirs(h)
    open(f"{h}/servlist.conf", "w").write("v=2.16.2\n\n"
        "N=xbnc\nI=y2k\ni=y2k_\nU=y2k\nR=y2k\n"
        f"P={LOGIN('hexchat')}:{PASSWORD}\nL=7\nE=UTF-8 (Unicode)\nF=9\nD=0\n"
        f"S=127.0.0.1/{TAP_PORT}\n"
        "C=timer 5 join #xbnc\nC=timer 8 msg #xbnc hello from hexchat\nC=timer 16 quit\n")
    open(f"{h}/hexchat.conf", "w").write("version = 2.16.2\ngui_slist_skip = 1\n"
        "irc_nick1 = y2k\nirc_user_name = y2k\nnet_throttle = 0\n")
    # HexChat stops at a dialog when run as root: then run it as "nobody".
    as_user = []
    if os.geteuid() == 0:
        subprocess.run(["chmod", "-R", "a+rwX", h])
        as_user = ["runuser", "-u", "nobody", "--"]
    subprocess.run(["timeout", "30", *as_user, "env", f"HOME={h}",
                    "xvfb-run", "-a", "hexchat", "-d", h], capture_output=True)

def run_mirc():
    # What mIRC 7.7x sends: CAP LS 302 and REQ of what it knows, PASS, a
    # lag PING, a typing TAGMSG and plain messages.
    s = socket.create_connection(("127.0.0.1", TAP_PORT), timeout=0.3)
    send = lambda l: s.sendall((l + "\r\n").encode())
    send("CAP LS 302"); send(f"PASS {LOGIN('mirc')}:{PASSWORD}"); send("NICK y2k"); send("USER y2k * * :y2k")
    time.sleep(1)
    send("CAP REQ :message-tags server-time multi-prefix userhost-in-names away-notify account-notify extended-join chghost invite-notify setname"); time.sleep(1)
    send("CAP END"); time.sleep(3)
    send("JOIN #xbnc"); time.sleep(1)
    send("@+typing=active TAGMSG #xbnc")
    send("PRIVMSG #xbnc :hello from mirc")
    send("PING :LAG123456"); time.sleep(8)
    send("QUIT :bye"); time.sleep(1); s.close()

RUN = {"irssi": run_irssi, "weechat": run_weechat, "epic5": run_epic5, "hexchat": run_hexchat, "mirc": run_mirc}

def attempt(name, tries):
    current["name"] = f"{name}-{tries}"
    bob.seen = []
    t = threading.Thread(target=RUN[name]); t.start()
    time.sleep(10)
    bob.send(f"PRIVMSG #xbnc :hello {name}, from bob"); bob.read(0.5)
    t.join(); bob.read(1)
    path = f"{BASE}/{current['name']}.raw"
    raw = open(path).read().splitlines() if os.path.exists(path) else []
    bad = 0
    down = [l[2:] for l in raw if l.startswith("< ")]
    up = [l[2:] for l in raw if l.startswith("> ")]
    # Error replies. Not counted: 451 to irssi's "JOIN :" probe before
    # registration, 422 (the server has no MOTD) and the server's own answer
    # to a command the client itself sent that this server does not have
    # (421 USERHOST, 501 for a user mode): a direct client gets the same.
    # TAGMSG is xBNC's job: any error about it counts.
    sent = {l.split()[0].upper() for l in up if l and not l.startswith("@")}
    def benign(l):
        p = l.split()
        if p[0].startswith("@"):
            p = p[1:]
        num, args = p[1], p[2:]
        if " 451 * " in l or num == "422":
            return True
        if num == "421" and len(args) > 1 and args[1].upper() != "TAGMSG" and args[1].upper() in sent:
            return True
        return num == "501" and "MODE" in sent
    errs_all = [l for l in down if re.match(r"^(@\S+ )?:\S+ [45]\d\d ", l)]
    errs = [l for l in errs_all if not benign(l)]
    notes = [l for l in errs_all if benign(l) and " 451 * " not in l and " 422 " not in l]
    checks = [
        ("greeting from the real server", any(l.startswith(f":{bob.server} 001 y2k ") for l in down)),
        ("real server version (004)", any(l.replace(" :", " ").endswith(f" 004 y2k {bob.myinfo}") for l in down)),
        ("xBNC notice", any("NOTICE" in l and "xBNC v" in l for l in down)),
        ("joined #xbnc", any(re.search(r" JOIN :?#xbnc", l) for l in down)),
        ("topic", any(" 332 y2k #xbnc " in l for l in down)),
        ("names with bob", any(" 353 y2k " in l and "bob" in l for l in down)),
        ("bob reads the client", any(f"hello from {name}" in l for l in bob.seen)),
        ("the client reads bob", any(f"hello {name}, from bob" in l for l in down)),
        ("no error replies (4xx/5xx)", not errs),
    ]
    if name == "mirc":
        checks.append(("PONG for the lag check", any("PONG" in l and "LAG123456" in l for l in down)))
    print(f"== {name}" + (" (second try)" if tries > 1 else ""))
    for what, ok in checks:
        print(f"  {'ok  ' if ok else 'FAIL'} {what}")
        bad += not ok
    for e in errs:
        print(f"       {e}")
    for e in notes:
        print(f"       (server's answer to the client's own command) {e}")
    caps = [l for l in up if l.startswith("CAP REQ")]
    if caps:
        print(f"       client asked: {caps[0][:150]}")
    tagmsg = [l for l in up if "TAGMSG" in l]
    if tagmsg:
        print(f"       client sent TAGMSG: {tagmsg[0][:100]}")
    return bad

failed = 0
for name in CLIENTS:
    # A client that fails is run once more: a slow machine can miss a
    # timing, while a real fault fails both times.
    bad = attempt(name, 1)
    if bad:
        bad = attempt(name, 2)
    failed += bad
bnc.terminate(); bnc.wait()
print(f"\n{'all passed' if not failed else f'{failed} failed'}")
sys.exit(1 if failed else 0)
