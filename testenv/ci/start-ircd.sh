#!/usr/bin/env bash
# Builds or installs an IRC server and starts it on 127.0.0.1:6667 for the
# real-IRCd tests (tests/real_ircd.rs). Used by the CI; works on Ubuntu.
#
#   testenv/ci/start-ircd.sh unrealircd|solanum
set -euo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
case "${1:-}" in
    unrealircd)
        sudo apt-get install -y build-essential pkg-config libssl-dev libpcre2-dev \
            libargon2-dev libsodium-dev libc-ares-dev libcurl4-openssl-dev libjansson-dev >/dev/null
        src="$(mktemp -d)"
        curl -fsSL https://www.unrealircd.org/downloads/unrealircd-latest.tar.gz \
            | tar -xz -C "$src" --strip-components=1
        cp "$HERE/unrealircd.config.settings" "$src/config.settings"
        (cd "$src" && ./Config -quick && make -j"$(nproc)" >/dev/null && make install >/dev/null)
        cp "$HERE/unrealircd.conf" "$HOME/unrealircd/conf/unrealircd.conf"
        # The TLS port needs a certificate; a short-lived self-signed one
        # when the build did not make it (its "mkcert" asks questions).
        tls="$HOME/unrealircd/conf/tls"
        if [[ ! -f "$tls/server.cert.pem" ]]; then
            openssl req -x509 -newkey ec -pkeyopt ec_paramgen_curve:prime256v1 -nodes \
                -keyout "$tls/server.key.pem" -out "$tls/server.cert.pem" \
                -days 7 -subj "/CN=unreal.test" 2>/dev/null
            chmod 600 "$tls/server.key.pem"
        fi
        "$HOME/unrealircd/unrealircd" start
        ;;
    solanum)
        # Built from source: recent Ubuntu releases no longer package it.
        sudo apt-get install -y build-essential pkg-config meson ninja-build flex bison \
            libsqlite3-dev libltdl-dev libssl-dev >/dev/null
        src="$(mktemp -d)"
        git clone -q --depth 1 https://github.com/solanum-ircd/solanum "$src"
        (cd "$src" && meson setup build --optimization 2 --prefix="$HOME/solanum" >/dev/null \
            && meson compile -C build >/dev/null && meson install -C build >/dev/null)
        cp "$HERE/solanum.conf" "$HOME/solanum/etc/ircd.conf"
        "$HOME/solanum/bin/solanum"
        ;;
    *)
        echo "usage: $0 unrealircd|solanum" >&2
        exit 2 ;;
esac
for _ in $(seq 60); do
    nc -z 127.0.0.1 6667 && { echo "$1 is listening on 127.0.0.1:6667"; exit 0; }
    sleep 2
done
echo "$1 did not start" >&2
[[ -f "$HOME/solanum/var/log/solanum/ircd.log" ]] && tail -50 "$HOME/solanum/var/log/solanum/ircd.log" >&2
[[ -f "$HOME/unrealircd/logs/ircd.log" ]] && tail -50 "$HOME/unrealircd/logs/ircd.log" >&2
exit 1
