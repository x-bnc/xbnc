#!/usr/bin/env bash
# shellcheck disable=SC2034  # variables read by the functions under test
# Tests of helpers of scripts/install.sh that do not need root or systemd:
# private addresses (installer summary), the ports of an existing
# configuration (--reconfigure) and the check of the port without SSL.
#
#   bash testenv/scripts/test-install.sh
set -uo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
INST="$HERE/scripts/install.sh"
T="$(mktemp -d)"
trap 'rm -rf "$T"; [[ -n "${LPID:-}" ]] && kill "$LPID" 2>/dev/null' EXIT
pass=0 fail=0
ok() { pass=$((pass + 1)); echo "  ok   $1"; }
ko() { fail=$((fail + 1)); echo "  FAIL $1: $2"; }
expect() { if [[ "$3" == "$2" ]]; then ok "$1"; else ko "$1" "wanted '$2', got '$3'"; fi; }

# The functions, taken from install.sh itself.
for f in is_private_ip current_ports valid_port valid_dcc port_busy plain_conflict; do
    sed -n "/^$f() {/,/^}/p" "$INST" >>"$T/fns.sh"
done
# shellcheck source=/dev/null
. "$T/fns.sh"
echo "install.sh tests"

for ip in 10.0.0.5 192.168.1.139 172.16.0.1 172.31.255.1 169.254.3.4 fd12:3456::1 fe80::1; do
    is_private_ip "$ip" && ok "private: $ip" || ko "private: $ip" "not private"
done
for ip in 203.0.113.10 8.8.8.8 172.32.0.1 172.15.0.1 100.64.0.1 2001:db8::1 11.0.0.1; do
    is_private_ip "$ip" && ko "public: $ip" "seen as private" || ok "public: $ip"
done

# Configurations as written by install.sh (write_config).
cat >"$T/single.toml" <<'C'
hostname = "203.0.113.10"
[database]
path = "/var/lib/xbnc/xbnc.db"
# IRC clients, with SSL/TLS.
[[listen]]
address = "0.0.0.0:8443"
tls_cert = "/etc/xbnc/tls/cert.pem"
tls_key = "/etc/xbnc/tls/key.pem"

# Without SSL, for clients on the local network only.
[[listen]]
address = "0.0.0.0:6667"
lan_only = true

[web]
address = "0.0.0.0:8443"
shared = true
session_hours = 12

[dcc]
ports = "50000-50100"

[history]
retention_days = 30
C
expect "current ports: single port" "1 8443 8443 6667 50000-50100" "$(current_ports "$T/single.toml")"
cat >"$T/two.toml" <<'C'
[[listen]]
address = "0.0.0.0:6697"
tls_cert = "/etc/xbnc/tls/cert.pem"
tls_key = "/etc/xbnc/tls/key.pem"

[[listen]]
address = "0.0.0.0:6668"
lan_only = true

[web]
address = "0.0.0.0:9443"
tls_cert = "/etc/xbnc/tls/cert.pem"
tls_key = "/etc/xbnc/tls/key.pem"
session_hours = 12
C
expect "current ports: one each, plain 6668, no DCC" "0 9443 6697 6668 off" "$(current_ports "$T/two.toml")"
cat >"$T/proxy.toml" <<'C'
[[listen]]
address = "0.0.0.0:6697"
tls_cert = "/etc/letsencrypt/live/bnc.example.org/fullchain.pem"
tls_key = "/etc/letsencrypt/live/bnc.example.org/privkey.pem"

[web]
address = "127.0.0.1:8080"
public_url = "https://bnc.example.org"
trust_proxy = true

[dcc]
ports = "51000-51010"
C
expect "current ports: behind Nginx, no plain port" "0 proxy 6697 off 51000-51010" "$(current_ports "$T/proxy.toml")"
printf 'hostname = "x"\n' >"$T/empty.toml"
expect "current ports: a configuration without listeners" "0 - - off off" "$(current_ports "$T/empty.toml")"

# The port without SSL: busy, the same as the IRC or panel port, or free.
if command -v ss >/dev/null && command -v python3 >/dev/null; then
    python3 -c 'import socket,time;s=socket.socket();s.setsockopt(socket.SOL_SOCKET,socket.SO_REUSEADDR,1);s.bind(("127.0.0.1",46667));s.listen();time.sleep(60)' &
    LPID=$!
    sleep 1
    PROXY=0 IRC_PORT=6697 WEB_PORT=8443
    PLAIN_PORT=46667; plain_conflict && ok "plain port used by another program is refused" || ko "busy plain port" "accepted"
    PLAIN_PORT=46668; plain_conflict && ko "free plain port" "refused" || ok "a free plain port is accepted"
    PLAIN_PORT=6697; plain_conflict && ok "plain port = IRC port is refused" || ko "plain = irc" "accepted"
    PLAIN_PORT=8443; plain_conflict && ok "plain port = panel port is refused" || ko "plain = web" "accepted"
    PROXY=1; PLAIN_PORT=8443; plain_conflict && ko "plain = web behind Nginx" "refused" || ok "behind Nginx the panel port does not count"
    PROXY=0; PLAIN_PORT=off; plain_conflict && ko "plain off" "refused" || ok "plain port off is never a conflict"
else
    echo "  skip plain port checks (needs ss and python3)"
fi

echo
echo "$pass passed, $fail failed"
[[ $fail -eq 0 ]]
