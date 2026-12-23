#!/bin/bash
# End-to-end tests of installing and updating xBNC, with the real .zip files.
# Run as root (CI runs it with sudo before a version is published):
#
#   testenv/e2e/run.sh OLDER.zip PREVIOUS.zip NEW.zip
#
# OLDER and PREVIOUS are the last two published versions, NEW the one being
# published (with its programs in bin/). Each case starts from a clean
# machine:
#   1-2  "Update now" in the panel from each published version: the root
#        helper (xbncd apply-update, as xbnc-update.service runs it) with
#        /run/xbnc-update on a noexec tmpfs, as /run is on Ubuntu and Debian;
#   3    the same when the new program does not start: it goes back to the
#        previous version and its database (and when "systemctl start"
#        itself fails);
#   4-5  unzip -o over the folder of each published version + update.sh;
#   6    a fresh install, also from a noexec folder.
# Users and data must survive every update, and nothing is ever built.
#
# systemctl is replaced by testenv/e2e/systemctl, which runs xbncd as the
# xbnc user in the background: the same on any machine. The panel's updates
# are signed with a throwaway key made here.
set -uo pipefail

[[ $EUID -eq 0 ]] || { echo "run as root" >&2; exit 2; }
[[ $# -eq 3 ]] || { echo "usage: $0 OLDER.zip PREVIOUS.zip NEW.zip" >&2; exit 2; }
HERE="$(cd "$(dirname "$0")" && pwd)"
ZA="$(realpath "$1")" ZB="$(realpath "$2")" ZN="$(realpath "$3")"
W="$(mktemp -d /tmp/xbnc-e2e.XXXXXX)"
chmod 0755 "$W"
export E2E_STATE="$W/state"
SHIM="$W/shim"
mkdir -p "$SHIM"
install -m 0755 "$HERE/systemctl" "$HERE/journalctl" "$SHIM/"
export PATH="$SHIM:$PATH"
WEB_PORT=18443 IRC_PORT=16697

pass=0 fail=0
ok() { pass=$((pass + 1)); echo "  ok   $1"; }
ko() { fail=$((fail + 1)); echo "  FAIL $1: ${2:-}"; }
expect() { if [[ "$3" == "$2" ]]; then ok "$1"; else ko "$1" "wanted '$2', got '$3'"; fi; }

zip_version() { unzip -p "$1" xbnc/Cargo.toml | sed -n '/^\[workspace.package\]/,/^\[/{s/^version *= *"\([^"]*\)".*/\1/p}' | head -n1; }
VA="$(zip_version "$ZA")" VB="$(zip_version "$ZB")" VN="$(zip_version "$ZN")"
[[ -n "$VA" && -n "$VB" && -n "$VN" ]] || { echo "cannot read the versions of the .zip files" >&2; exit 2; }
echo "Versions: $VA, $VB -> $VN"

made_sd=0
[[ -d /run/systemd/system ]] || { mkdir -p /run/systemd/system; made_sd=1; }

clean() {
    systemctl stop xbnc >/dev/null 2>&1
    pkill -u xbnc -x xbncd 2>/dev/null
    sleep 0.5
    umount /run/xbnc-update 2>/dev/null
    umount "$W/nx" 2>/dev/null
    rm -rf /etc/xbnc /var/lib/xbnc /var/cache/xbnc /var/backups/xbnc /run/xbnc-update \
        /usr/local/bin/xbncd /usr/local/bin/xbncd.prev \
        /etc/systemd/system/xbnc.service /etc/systemd/system/xbnc-update.service \
        /etc/systemd/system/xbnc-update.path "$E2E_STATE" "$W/c"
    mkdir -p "$W/c"
}
finish() {
    clean
    rm -rf "$W"
    [[ $made_sd -eq 1 ]] && rmdir /run/systemd/system 2>/dev/null
    echo
    echo "$pass passed, $fail failed"
    [[ $fail -eq 0 ]]
}
trap 'finish; exit $?' EXIT

# The new program signs the test updates and makes their key.
mkdir -p "$W/new" && unzip -q "$ZN" "xbnc/bin/*" -d "$W/new"
SIGNER="$(ls "$W"/new/xbnc/bin/xbncd-linux-"$(uname -m)" 2>/dev/null)"
[[ -x "$SIGNER" ]] || { echo "the new .zip has no program for $(uname -m)" >&2; exit 2; }
PUB="$("$SIGNER" release keygen --out "$W/test-release.key" | awk '/^Public key:/{print $3}')"
mkdir -p "$W/signed" && cp "$ZN" "$W/signed/" && "$SIGNER" release sign --key "$W/test-release.key" "$W/signed/${ZN##*/}" >/dev/null

install_from() { # ZIP DIR [bash]: unzip and run install.sh, then add data that must survive
    mkdir -p "$2" && (cd "$2" && unzip -q -o "$1" && cd xbnc &&
        ${3:-} ./scripts/install.sh --ip 127.0.0.1 --web-port "$WEB_PORT" --irc-port "$IRC_PORT" \
            --no-firewall --no-ident --language en >"$2/install.log" 2>&1)
    su -s /bin/sh xbnc -c 'XBNC_CONFIG=/etc/xbnc/xbnc.toml XBNC_PASSWORD=e2e-Password-1 /usr/local/bin/xbncd user add e2euser' >/dev/null 2>&1
}
set_test_key() {
    if grep -q '^\[updates\]' /etc/xbnc/xbnc.toml; then
        sed -i "/^\[updates\]/a public_key = \"$PUB\"" /etc/xbnc/xbnc.toml
    else
        printf '\n[updates]\npublic_key = "%s"\n' "$PUB" >>/etc/xbnc/xbnc.toml
    fi
    systemctl restart xbnc
}
queue() { # what the daemon leaves after "Update now"
    local d=/var/lib/xbnc/updates n="${ZN##*/}"
    install -d -o xbnc -g xbnc -m 0750 "$d"
    install -o xbnc -g xbnc -m 0640 "$W/signed/$n" "$W/signed/$n.sig" "$d/"
    printf '{"package":"%s","requested_by":"admin","at":1}' "$n" >"$d/pending.json"
    chown xbnc:xbnc "$d/pending.json"
}
helper() { # the root helper, as xbnc-update.service runs it, with /run noexec
    mkdir -p /run/xbnc-update && mount -t tmpfs -o noexec,nosuid,nodev,mode=0700 tmpfs /run/xbnc-update
    XBNC_CONFIG=/etc/xbnc/xbnc.toml /usr/local/bin/xbncd apply-update >"$W/helper.log" 2>&1
    umount /run/xbnc-update
}
installed() { /usr/local/bin/xbncd --version 2>/dev/null | awk '{print $2}'; }
result() { python3 -c 'import json; d=json.load(open("/var/lib/xbnc/updates/result.json")); print("ok" if d["ok"] else "fail: " + " ".join(d["message"].split()))' 2>&1; }
running() { systemctl is-active --quiet xbnc && echo running || echo stopped; }
users() { python3 -c 'import sqlite3, glob; f = (glob.glob("/var/lib/xbnc/*.db") + [""])[0]; print(sqlite3.connect(f).execute("select count(*) from users").fetchone()[0])' 2>&1 | tail -n1; }
check() { # NAME CONDITION...: ok if the condition holds
    local name="$1"
    shift
    if "$@"; then ok "$name"; else ko "$name"; fi
}
built() {
    if grep -qiE "cargo|rustup|compiling" "$1"; then
        ko "nothing built" "$(grep -iE 'cargo|rustup|compiling' "$1" | head -n2)"
    else
        ok "nothing built"
    fi
}

case=0
for from in "$ZA:$VA" "$ZB:$VB"; do
    case=$((case + 1))
    z="${from%%:*}" v="${from##*:}"
    echo "== $case. $v -> $VN with \"Update now\" in the panel, /run noexec"
    clean; install_from "$z" "$W/c"; expect "$v installed" "$v" "$(installed)"; set_test_key
    expect "$v running" running "$(running)"
    before="$(users)"
    queue; helper
    expect "panel result" ok "$(result)"
    expect "$VN installed" "$VN" "$(installed)"
    expect "xBNC running" running "$(running)"
    expect "users kept" "$before" "$(users)"
    built "$W/helper.log"
    check "the previous program is kept" test -x /usr/local/bin/xbncd.prev
done

for hard in 0 1; do
    echo "== 3$([[ $hard -eq 1 ]] && echo b). $VB -> $VN, the new program does not start$([[ $hard -eq 1 ]] && echo ' ("systemctl start" fails)')"
    clean; install_from "$ZB" "$W/c"; set_test_key
    before="$(users)"
    queue; E2E_FAIL_VERSION="$VN" E2E_FAIL_HARD="$hard" helper
    r="$(result)"
    if [[ "$r" == fail:* ]]; then ok "the panel reports the failure"; else ko "the panel reports the failure" "$r"; fi
    expect "back on $VB" "$VB" "$(installed)"
    expect "$VB running again" running "$(running)"
    expect "users kept" "$before" "$(users)"
done

case=3
for from in "$ZB:$VB" "$ZA:$VA"; do
    case=$((case + 1))
    z="${from%%:*}" v="${from##*:}"
    echo "== $case. $v -> $VN by hand: unzip -o over its folder, update.sh"
    clean; install_from "$z" "$W/c"
    before="$(users)"
    t0=$(date +%s)
    (cd "$W/c" && unzip -q -o "$ZN" && cd xbnc && ./scripts/update.sh --no-ident --language en >"$W/c/update.log" 2>&1)
    expect "update.sh" 0 "$?"
    expect "$VN installed" "$VN" "$(installed)"
    expect "xBNC running" running "$(running)"
    expect "users kept" "$before" "$(users)"
    built "$W/c/update.log"
    echo "       ($(( $(date +%s) - t0 )) s)"
done

echo "== 6. a fresh install of $VN, and from a noexec folder"
clean; install_from "$ZN" "$W/c"
expect "$VN installed" "$VN" "$(installed)"
expect "xBNC running" running "$(running)"
built "$W/c/install.log"
check "panel updates set up" test -f /etc/systemd/system/xbnc-update.path
clean; mkdir -p "$W/nx" && mount -t tmpfs -o noexec tmpfs "$W/nx"
install_from "$ZN" "$W/nx" bash
expect "$VN installed from a noexec folder" "$VN" "$(installed)"
expect "xBNC running" running "$(running)"
systemctl stop xbnc
