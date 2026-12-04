#!/usr/bin/env bash
# Idents with oidentd: each network answers with the ident (user name) set
# for it in xBNC, without the ~, instead of the system user `xbnc`.
#
#   sudo ./scripts/ident.sh          turn it on (installs oidentd if missing)
#   sudo ./scripts/ident.sh --off    turn it off (oidentd stays installed)
#
# Turning it on: installs oidentd if it is not there, lets the xbnc user
# answer for its own connections (a block in /etc/oidentd.conf, between
# "xBNC" marks; the rest of the file is left alone), lets oidentd enter the
# home of xbnc (mode 0711: it can open the file, not list or read anything
# else), adds [ident] to xbnc.toml, opens port 113 in ufw and restarts
# oidentd and xBNC. A copy of every file it changes is kept (.bak-DATE).
set -euo pipefail

SRC_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
# shellcheck source=scripts/i18n.sh
. "$SRC_DIR/scripts/i18n.sh"
CONF=/etc/xbnc/xbnc.toml
LANGUAGE="$(sed -n 's/^language *= *"\([A-Za-z-]*\)".*/\1/p' "$CONF" 2>/dev/null | head -n1)"
xbnc_language_exists "${LANGUAGE:-x}" || LANGUAGE=en
xbnc_load_texts "$LANGUAGE"

OFF=0
RESTART=1   # --no-restart: the installer starts xBNC itself (or not, with --no-start)
FIREWALL=1  # --no-firewall: leave ufw alone (the installer's --no-firewall)
for a in "$@"; do
    case "$a" in
        --off) OFF=1 ;;
        --no-restart) RESTART=0 ;;
        --no-firewall) FIREWALL=0 ;;
        -h|--help) echo "Usage: sudo $0 [--off] [--no-restart] [--no-firewall]"; exit 0 ;;
        *) die unknown_option "$a" ;;
    esac
done
[[ $EUID -eq 0 ]] || die run_it_as_root_sudo "$0"
[[ -f "$CONF" ]] || die ident_xbnc_is_not_installed "$CONF"
command -v systemctl >/dev/null || die systemd_is_required

XBNC_HOME="$(getent passwd xbnc | cut -d: -f6)"
[[ -n "$XBNC_HOME" && -d "$XBNC_HOME" ]] || die ident_no_xbnc_user
OID_CONF=/etc/oidentd.conf
STAMP="$(date +%Y%m%d-%H%M%S)"
MARK_BEGIN="# xBNC: begin (scripts/ident.sh)"
MARK_END="# xBNC: end"

# Removes the [ident] section of xbnc.toml (up to the next section), with
# the comment and the blank line this script put before it.
drop_ident_section() {
    awk '
    /^# Idents through oidentd \(scripts\/ident\.sh\)/ || /^# with its own user name\.$/ {next}
    /^\[ident\][[:space:]]*$/ {skip=1; next}
    /^\[/ {skip=0}
    skip {next}
    /^[[:space:]]*$/ {if (held) print ""; held=1; next}
    {if (held) print ""; held=0; print}
    END {if (held && !skip) print ""}' "$CONF"
}

# oidentd runs either as a daemon (oidentd.service, which reads
# /etc/oidentd.conf when it starts) or started on each query by
# oidentd.socket (which reads it every time). Whichever is in use stays.
restart_oidentd() {
    if systemctl is-active --quiet oidentd.service 2>/dev/null; then
        systemctl restart oidentd.service
    fi
}
start_oidentd() {
    if systemctl is-active --quiet oidentd.service 2>/dev/null || systemctl is-active --quiet oidentd.socket 2>/dev/null; then
        restart_oidentd
    elif [[ -n "$(systemctl list-unit-files oidentd.socket --no-legend 2>/dev/null)" ]]; then
        systemctl enable --now oidentd.socket >/dev/null 2>&1
    else
        systemctl enable --now oidentd.service >/dev/null 2>&1
    fi
}

if [[ $OFF -eq 1 ]]; then
    step ident_turning_off
    if grep -q '^\[ident\]' "$CONF"; then
        cp -p "$CONF" "$CONF.bak-$STAMP"
        drop_ident_section > "$CONF.tmp"
        cat "$CONF.tmp" > "$CONF"
        rm -f "$CONF.tmp"
    fi
    if [[ -f "$OID_CONF" ]] && grep -qF "$MARK_BEGIN" "$OID_CONF"; then
        cp -p "$OID_CONF" "$OID_CONF.bak-$STAMP"
        awk -v b="$MARK_BEGIN" -v e="$MARK_END" '
        $0 == b {skip=1; held=0; next}
        skip && $0 == e {skip=0; next}
        skip {next}
        /^[[:space:]]*$/ {if (held) print ""; held=1; next}
        {if (held) print ""; held=0; print}
        END {if (held) print ""}' "$OID_CONF" > "$OID_CONF.tmp"
        cat "$OID_CONF.tmp" > "$OID_CONF"
        rm -f "$OID_CONF.tmp"
    fi
    rm -f "$XBNC_HOME/.oidentd.conf"
    chmod 0700 "$XBNC_HOME"
    restart_oidentd
    if [[ $RESTART -eq 1 ]]; then systemctl restart xbnc; fi
    say ident_off_done
    exit 0
fi

step ident_turning_on
# An xBNC older than 1.1.3 does not know [ident] and would not start.
XBNCD="$(command -v xbncd || echo /usr/local/bin/xbncd)"
VER="$("$XBNCD" --version 2>/dev/null | awk '{print $2}')"
if [[ -z "$VER" || "$(printf '%s\n1.1.3\n' "$VER" | sort -V | head -n1)" != 1.1.3 ]]; then
    die ident_needs_newer_xbnc
fi
# 1. oidentd
if ! command -v oidentd >/dev/null; then
    note 4 ident_installing_oidentd
    if command -v apt-get >/dev/null; then
        DEBIAN_FRONTEND=noninteractive apt-get install -y -q oidentd >/dev/null
    elif command -v dnf >/dev/null; then
        dnf install -y -q oidentd >/dev/null
    else
        die ident_install_oidentd_yourself
    fi
fi
# Another ident server on port 113 would answer instead of oidentd. When
# oidentd is started by its socket, systemd itself (pid 1) holds the port.
port113_owner_ok() {
    local l="$1"
    [[ "$l" == *oidentd* ]] && return 0
    [[ "$l" == *'"systemd",pid=1,'* ]] && systemctl list-sockets --all --no-legend 2>/dev/null | grep -E '(^|[[:space:]])[^[:space:]]*:113[[:space:]]' | grep -q 'oidentd\.socket'
}
if command -v ss >/dev/null; then
    while IFS= read -r l; do
        [[ -n "$l" ]] || continue
        port113_owner_ok "$l" || die ident_port_113_busy "$l"
    done < <(ss -ltnpH 'sport = :113' 2>/dev/null)
fi

# 2. Let the xbnc user answer for its own connections.
touch "$OID_CONF"
if grep -qE '^[[:space:]]*user[[:space:]]+"?xbnc"?[[:space:]]*\{' "$OID_CONF" && ! grep -qF "$MARK_BEGIN" "$OID_CONF"; then
    die ident_oidentd_has_xbnc_block "$OID_CONF"
fi
if ! grep -qF "$MARK_BEGIN" "$OID_CONF"; then
    cp -p "$OID_CONF" "$OID_CONF.bak-$STAMP"
    cat >> "$OID_CONF" <<EOF

$MARK_BEGIN
# xBNC answers each IRC server with the ident set for that network.
user "xbnc" {
	default {
		allow spoof
		allow spoof_all
	}
}
$MARK_END
EOF
fi

# 3. oidentd reads ~xbnc/.oidentd.conf with its own user: it must be able
# to enter the directory. Everything inside stays private to xbnc.
chmod 0711 "$XBNC_HOME"

# 4. [ident] in xbnc.toml
if ! grep -q '^\[ident\]' "$CONF"; then
    CHECKED=0
    "$XBNCD" -c "$CONF" check-config >/dev/null 2>&1 && CHECKED=1
    cp -p "$CONF" "$CONF.bak-$STAMP"
    printf '\n# Idents through oidentd (scripts/ident.sh): each network answers\n# with its own user name.\n[ident]\noidentd_file = "%s/.oidentd.conf"\n' "$XBNC_HOME" >> "$CONF"
    if [[ $CHECKED -eq 1 ]] && ! "$XBNCD" -c "$CONF" check-config >/dev/null 2>&1; then
        cp -p "$CONF.bak-$STAMP" "$CONF"
        die ident_config_refused "$CONF"
    fi
fi

# 5. Port 113 and services
if [[ $FIREWALL -eq 1 ]] && command -v ufw >/dev/null && ufw status 2>/dev/null | grep -q "Status: active"; then
    ufw allow 113/tcp >/dev/null
fi
start_oidentd
if [[ $RESTART -eq 1 ]]; then systemctl restart xbnc; fi
say ident_on_done
note 4 ident_cloud_firewall
if [[ $RESTART -eq 1 ]]; then note 4 ident_reconnect; fi
