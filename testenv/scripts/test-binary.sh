#!/usr/bin/env bash
# Tests of scripts/binary.sh: which xbncd binary the installer and update.sh
# take. Runs without root and without network (downloads are simulated).
#
#   bash testenv/scripts/test-binary.sh
set -uo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
T="$(mktemp -d)"
trap 'rm -rf "$T"' EXIT
pass=0 fail=0
ok() { pass=$((pass + 1)); echo "  ok   $1"; }
ko() { fail=$((fail + 1)); echo "  FAIL $1: $2"; }

# A fake xbncd that prints its version.
fake_bin() { printf '#!/bin/sh\necho "xbncd %s"\n' "$2" >"$1"; chmod 0755 "$1"; }

# A source folder like the real one, version 9.9.9.
new_src() {
    local s="$T/src-$1"
    rm -rf "$s"; mkdir -p "$s/crates/xbncd/src" "$s/web/dist" "$s/locales" "$s/scripts" "$s/target/release"
    printf '[workspace]\nmembers = []\n\n[workspace.package]\nversion = "9.9.9"\n' >"$s/Cargo.toml"
    echo "lock" >"$s/Cargo.lock"; echo "fn main(){}" >"$s/crates/xbncd/src/main.rs"
    echo "{}" >"$s/locales/en.json"; echo "<html>" >"$s/web/dist/index.html"
    cp "$HERE/scripts/binary.sh" "$s/scripts/"
    touch -d '2026-01-01 00:00' "$s/Cargo.toml" "$s/Cargo.lock" "$s/crates/xbncd/src/main.rs" "$s/locales/en.json" "$s/web/dist/index.html"
    echo "$s"
}

# The release "on GitHub": a folder served by the fetch() stub.
REL="$T/release"
make_release() { # make_release asset|zip|bad
    rm -rf "$REL"; mkdir -p "$REL/z/xbnc/bin"
    local arch; case "$(uname -m)" in aarch64|arm64) arch=aarch64 ;; *) arch=x86_64 ;; esac
    fake_bin "$REL/z/xbnc/bin/xbncd-linux-$arch" 9.9.9
    (cd "$REL/z/xbnc/bin" && sha256sum "xbncd-linux-$arch" >SHA256SUMS)
    (cd "$REL/z" && zip -qr "$REL/xbnc-9.9.9.zip" xbnc)
    case "$1" in
        asset) cp "$REL/z/xbnc/bin/xbncd-linux-$arch" "$REL/"; (cd "$REL" && sha256sum "xbncd-linux-$arch" "xbnc-9.9.9.zip" >SHA256SUMS) ;;
        zip) (cd "$REL" && sha256sum "xbnc-9.9.9.zip" >SHA256SUMS) ;;
        bad) cp "$REL/z/xbnc/bin/xbncd-linux-$arch" "$REL/"; (cd "$REL" && sha256sum "xbnc-9.9.9.zip" >SHA256SUMS && echo "0000000000000000000000000000000000000000000000000000000000000000  xbncd-linux-$arch" >>SHA256SUMS) ;;
        oldver) fake_bin "$REL/xbncd-linux-$arch" 9.9.8; (cd "$REL" && sha256sum "xbncd-linux-$arch" >SHA256SUMS) ;;
    esac
}

# Runs xbnc_get_binary in SRC and prints what it chose.
choose() { # choose SRC FORCE
    (
        # shellcheck disable=SC2034  # used by binary.sh
        SRC_DIR="$1" LANGUAGE=en BINARY=""
        export XBNC_BINARY_CACHE="$T/cache-$RANDOM"
        note() { :; }; step() { :; }; die() { echo "DIE $*"; exit 1; }; t() { echo "$*"; }
        command() { if [[ "$1" == -v && "${2:-}" == curl ]]; then return 0; fi; builtin command "$@"; }
        # shellcheck source=/dev/null
        . "$1/scripts/binary.sh"
        fetch() { local f="$REL/${1##*/}"; [[ -f "$f" ]] && cp "$f" "$2"; }
        # A real noexec mount needs root: NOEXEC=1 makes bin/ count as one.
        if [[ "${NOEXEC:-0}" == 1 ]]; then is_noexec() { [[ "$1" == */bin ]]; }; fi
        build_from_source() { BINARY="BUILT"; }
        xbnc_get_binary "$2"
        case "$BINARY" in
            BUILT) echo build ;;
            "$1"/target/release/xbncd) echo target ;;
            "$1"/bin/*) echo bin ;;
            "$XBNC_BINARY_CACHE"/*) echo download ;;
            *) echo "other:$BINARY" ;;
        esac
    )
}
expect() { # expect NAME WANT GOT
    if [[ "$3" == "$2" ]]; then ok "$1"; else ko "$1" "wanted $2, got $3"; fi
}
git_tag() { # git_tag SRC: a clean clone on tag v9.9.9 with a github origin
    (cd "$1" && git init -q && git add -A && git -c user.name=t -c user.email=t@t commit -qm r && git tag v9.9.9 \
        && git remote add origin https://github.com/x-bnc/xbnc.git)
}
echo "binary.sh tests"
command -v zip >/dev/null && command -v unzip >/dev/null || { echo "needs zip and unzip"; exit 2; }

s="$(new_src a)"; fake_bin "$s/target/release/xbncd" 9.9.9
expect "built binary newer than the code is used" target "$(choose "$s" 0)"

touch "$s/crates/xbncd/src/main.rs"
expect "after a code change (git pull) the old build is not used" build "$(choose "$s" 0)"

s="$(new_src b)"; fake_bin "$s/target/release/xbncd" 9.9.9
expect "--build always builds" build "$(choose "$s" 1)"

s="$(new_src c)"; arch="$(case "$(uname -m)" in aarch64|arm64) echo aarch64 ;; *) echo x86_64 ;; esac)"
mkdir -p "$s/bin"; fake_bin "$s/bin/xbncd-linux-$arch" 9.9.9; (cd "$s/bin" && sha256sum "xbncd-linux-$arch" >SHA256SUMS)
expect "the .zip of a release uses its ready-made binary" bin "$(choose "$s" 0)"
echo tampered >>"$s/bin/xbncd-linux-$arch"
expect "a ready-made binary that does not match SHA256SUMS is not used" build "$(choose "$s" 0)"

s="$(new_src c2)"
mkdir -p "$s/bin"; fake_bin "$s/bin/xbncd-linux-$arch" 9.9.8; (cd "$s/bin" && sha256sum "xbncd-linux-$arch" >SHA256SUMS)
expect "a ready-made binary of another version (old bin/) is not used" build "$(choose "$s" 0)"
fake_bin "$s/bin/xbncd-linux-$arch" 9.9.91; (cd "$s/bin" && sha256sum "xbncd-linux-$arch" >SHA256SUMS)
expect "the version must match as a whole (9.9.91 is not 9.9.9)" build "$(choose "$s" 0)"

# Updates from the panel unpack the .zip in /run, which Ubuntu and Debian
# mount noexec: the binary there cannot run. Simulated with a binary that
# refuses to run from bin/ and NOEXEC=1 (a real noexec mount needs root).
s="$(new_src c3)"
mkdir -p "$s/bin"
# shellcheck disable=SC2016  # $0 is for the fake binary
printf '#!/bin/sh\ncase "$0" in */bin/*) exit 126 ;; esac\necho "xbncd 9.9.9"\n' >"$s/bin/xbncd-linux-$arch"
chmod 0755 "$s/bin/xbncd-linux-$arch"; (cd "$s/bin" && sha256sum "xbncd-linux-$arch" >SHA256SUMS)
expect "noexec folder: the checked binary is copied to the cache and used" download "$(NOEXEC=1 choose "$s" 0)"
expect "a folder that allows running programs: nothing is copied, as before" build "$(choose "$s" 0)"
printf '#!/bin/sh\nexit 126\n' >"$s/bin/xbncd-linux-$arch"; (cd "$s/bin" && sha256sum "xbncd-linux-$arch" >SHA256SUMS)
expect "a binary that runs nowhere is not used" build "$(NOEXEC=1 choose "$s" 0)"

# The same with a real noexec mount, when the tests run as root (CI runs
# them with sudo).
if [[ $EUID -eq 0 ]] && mkdir -p "$T/noexec" && mount -t tmpfs -o noexec,size=16m tmpfs "$T/noexec" 2>/dev/null; then
    s="$T/noexec/src"; cp -r "$(new_src c4)" "$s"
    mkdir -p "$s/bin"; fake_bin "$s/bin/xbncd-linux-$arch" 9.9.9; (cd "$s/bin" && sha256sum "xbncd-linux-$arch" >SHA256SUMS)
    expect "real noexec mount: the checked binary is copied to the cache and used" download "$(choose "$s" 0)"
    umount "$T/noexec"
else
    echo "  skip real noexec mount (needs root)"
fi

s="$(new_src d)"; git_tag "$s"; make_release asset
expect "git clone on the release tag downloads the release binary" download "$(choose "$s" 0)"
make_release zip
expect "1.0.0-style release: the binary is taken from the .zip" download "$(choose "$s" 0)"
make_release bad
expect "a downloaded binary that does not match SHA256SUMS is not used" build "$(choose "$s" 0)"
make_release oldver
expect "a downloaded binary of another version is not used" build "$(choose "$s" 0)"
make_release asset
echo "change" >>"$s/crates/xbncd/src/main.rs"
expect "local changes in the clone: it is built, not downloaded" build "$(choose "$s" 0)"

s="$(new_src e)"; git_tag "$s"; (cd "$s" && echo x >>Cargo.lock && git -c user.name=t -c user.email=t@t commit -qam dev)
expect "a commit after the tag: it is built" build "$(choose "$s" 0)"

s="$(new_src f)"; git_tag "$s"; (cd "$s" && git remote set-url origin https://example.org/x/y.git)
expect "an origin that is not github.com: nothing is downloaded" build "$(choose "$s" 0)"

s="$(new_src g)"; git_tag "$s"; fake_bin "$s/target/release/xbncd" 9.9.9
expect "an up-to-date build is preferred to downloading" target "$(choose "$s" 0)"

echo
echo "$pass passed, $fail failed"
[[ $fail -eq 0 ]]
