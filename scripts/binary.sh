# shellcheck shell=bash
# Finds the xbncd binary to install. Sourced by install.sh and update.sh,
# which set SRC_DIR and LANGUAGE and load the texts (i18n.sh).
#
# In order:
#   1. --binary PATH, if given;
#   2. with --build, it builds it (step 6);
#   3. the ready-made binary for this machine in bin/ (the .zip of a
#      release, built by GitHub from the release tag; checked against
#      bin/SHA256SUMS), unless target/release/xbncd was built here
#      afterwards from the same code. If bin/ has no binary that matches
#      bin/SHA256SUMS (the .zip of 1.1.8 brought only the checksums, or an
#      older binary is left from a .zip unpacked in the same folder), the
#      right one is downloaded from the GitHub release of this version and
#      used only if it matches: it never builds because of that;
#   4. target/release/xbncd, if it was built and no source file is newer
#      (after "git pull" the changed files are newer, so it is rebuilt);
#   5. a git clone exactly on a release tag (vX.Y.Z, without local changes)
#      downloads the ready-made binary of that release from GitHub, checked
#      against the release's SHA256SUMS and by its --version;
#   6. otherwise it builds it: scripts/prereqs.sh installs what is missing
#      (build tools and Rust) and cargo builds it as the owner of the
#      source folder.
# Sets BINARY to the result.

ready_made_binary() { # prints the path of a verified ready-made binary, or nothing
    local arch file sums
    case "$(uname -m)" in
        x86_64|amd64) arch=x86_64 ;;
        aarch64|arm64) arch=aarch64 ;;
        *) return 0 ;;
    esac
    file="$SRC_DIR/bin/xbncd-linux-$arch"
    sums="$SRC_DIR/bin/SHA256SUMS"
    if [[ ! -e "$file" && -f "$sums" ]]; then
        pinned_release_binary "$arch"
        return 0
    fi
    [[ -f "$file" && -f "$sums" ]] || return 0
    if ! (cd "$SRC_DIR/bin" && grep " xbncd-linux-$arch\$" SHA256SUMS | sha256sum -c --quiet - >/dev/null 2>&1); then
        note 4 bin_the_ready_made_binary_does "$file" >&2
        # Usually a program left by an older .zip unpacked in the same
        # folder: the right one is downloaded instead of building.
        pinned_release_binary "$arch"
        return 0
    fi
    chmod 0755 "$file" 2>/dev/null || true
    if ! "$file" --version >/dev/null 2>&1; then
        # The folder may not allow running programs (noexec), as /run on
        # Ubuntu and Debian, where updates from the panel unpack the .zip:
        # the checked binary is then copied to the cache and run from there.
        file="$(runnable_copy "$file" "$arch")"
        if [[ -z "$file" ]]; then
            note 4 bin_the_ready_made_binary_does_2 >&2
            return 0
        fi
    fi
    # A bin/ left from another version (an old .zip folder updated with git)
    # must never replace the code being installed with an older program.
    local ver
    ver="$(source_version)"
    if [[ -n "$ver" ]] && ! "$file" --version 2>/dev/null \
        | awk -v v="$ver" '{ for (i = 1; i <= NF; i++) if ($i == v) f = 1 } END { exit !f }'; then
        note 4 bin_the_ready_made_binary_is_for "$ver" >&2
        return 0
    fi
    echo "$file"
}

# True if DIR is on a filesystem mounted noexec (findmnt, or /proc/mounts).
is_noexec() { # is_noexec DIR
    local opts
    if command -v findmnt >/dev/null; then
        opts="$(findmnt -no OPTIONS -T "$1" 2>/dev/null | head -n1)"
    fi
    if [[ -z "${opts:-}" ]]; then
        # The longest mount point that contains DIR.
        opts="$(awk -v d="$(cd "$1" 2>/dev/null && pwd -P)" '
            { m = $2; gsub(/\\040/, " ", m)
              if ((d == m || index(d, (m == "/" ? "/" : m "/")) == 1) && length(m) >= best) { best = length(m); o = $4 } }
            END { print o }' /proc/mounts 2>/dev/null)"
    fi
    [[ ",${opts:-}," == *,noexec,* ]]
}

# FILE is a binary already checked against its SHA256SUMS that cannot run
# where it is. Only if its folder is on a filesystem mounted noexec, it is
# copied to the binary cache (owned by root) and the copy is printed if it
# runs there; otherwise nothing is printed, as before.
runnable_copy() { # runnable_copy FILE ARCH
    local file="$1" arch="$2" ver cache dir
    is_noexec "${file%/*}" || return 0
    ver="$(source_version)"
    [[ -n "$ver" ]] || return 0
    dir="${XBNC_BINARY_CACHE:-/var/cache/xbnc}"
    cache="$dir/xbncd-$ver-linux-$arch"
    install -d -m 0755 "$dir" 2>/dev/null || return 0
    note 4 bin_the_folder_does_not_allow "${file%/*}" "$dir" >&2
    install -m 0755 "$file" "$cache.new" 2>/dev/null || return 0
    if cmp -s "$file" "$cache.new" && "$cache.new" --version >/dev/null 2>&1; then
        mv -f "$cache.new" "$cache"
        echo "$cache"
    else
        rm -f "$cache.new"
    fi
}

# The checksum bin/SHA256SUMS gives for FILE NAME, or nothing.
pinned_sum() {
    awk -v n="$1" '$2 == n || $2 == "*" n { print $1; exit }' "$SRC_DIR/bin/SHA256SUMS"
}

# bin/SHA256SUMS lists the binary but bin/ has no binary that matches it
# (the .zip of 1.1.8, or an older binary left in the folder): it is
# downloaded from the GitHub release of this version and used only if its
# SHA-256 is the one written in the .zip and it says it is this version.
pinned_release_binary() { # pinned_release_binary ARCH: prints the path, or nothing
    local arch="$1" name="xbncd-linux-$1" want ver slug cache tmp
    want="$(pinned_sum "$name")"
    [[ "$want" =~ ^[0-9a-f]{64}$ ]] || return 0
    ver="$(source_version)"
    [[ -n "$ver" ]] || return 0
    cache="${XBNC_BINARY_CACHE:-/var/cache/xbnc}/xbncd-$ver-linux-$arch"
    if [[ -f "$cache" && "$(sha256sum "$cache" | cut -d' ' -f1)" == "$want" ]]; then
        echo "$cache"
        return 0
    fi
    command -v curl >/dev/null || command -v wget >/dev/null || { note 4 bin_the_release_binary_could_not "$ver" >&2; return 0; }
    slug="${XBNC_RELEASE_REPOSITORY:-$(release_slug)}"
    slug="${slug:-x-bnc/xbnc}"
    note 4 bin_downloading_the_release_binary "$ver" "$slug" >&2
    # Downloaded next to the cache, not in /tmp, which may not allow running
    # programs (noexec).
    install -d -m 0755 "${cache%/*}" 2>/dev/null || true
    tmp="$(mktemp -d "${cache%/*}/.download.XXXXXX" 2>/dev/null || mktemp -d)"
    if fetch "https://github.com/$slug/releases/download/v$ver/$name" "$tmp/$name"         && [[ "$(sha256sum "$tmp/$name" | cut -d' ' -f1)" == "$want" ]]; then
        chmod 0755 "$tmp/$name"
        if [[ "$("$tmp/$name" --version 2>/dev/null)" == *" $ver"* ]]; then
            install -d -m 0755 "${cache%/*}"
            install -m 0755 "$tmp/$name" "$cache"
            rm -rf "$tmp"
            echo "$cache"
            return 0
        fi
        note 4 bin_the_ready_made_binary_does_2 >&2
    fi
    rm -rf "$tmp"
    note 4 bin_the_release_binary_could_not "$ver" >&2
    return 0
}

build_from_source() {
    local owner home cargo mem_kb swap_kb free_kb
    # Updates started from the panel never build: they need the ready-made binary.
    [[ "${XBNC_UNATTENDED:-0}" != 1 ]] || die bin_no_build_from_the_panel
    step bin_preparing_to_build_from_the
    bash "$SRC_DIR/scripts/prereqs.sh" --language "$LANGUAGE" || die bin_build_requirements_are_missing
    owner="$(stat -c %U "$SRC_DIR")"
    home="$(getent passwd "$owner" | cut -d: -f6)"
    cargo="$home/.cargo/bin/cargo"
    if [[ ! -x "$cargo" ]]; then
        cargo="$(command -v cargo || true)"
    fi
    [[ -n "$cargo" ]] || die bin_cargo_not_found

    # A release build needs about 2 GB of memory and 3 GB of disk.
    mem_kb="$(awk '/^MemTotal:/{print $2}' /proc/meminfo 2>/dev/null || echo 0)"
    swap_kb="$(awk '/^SwapTotal:/{print $2}' /proc/meminfo 2>/dev/null || echo 0)"
    if (( mem_kb + swap_kb < 1900000 )); then
        note 4 bin_warning_this_machine_has_less
        note 4 bin_if_it_fails_add_swap
        echo "      sudo fallocate -l 2G /swapfile && sudo chmod 600 /swapfile && sudo mkswap /swapfile && sudo swapon /swapfile"
    fi
    free_kb="$(df -Pk "$SRC_DIR" | awk 'NR==2{print $4}')"
    if (( free_kb < 3000000 )); then
        die bin_about_3_gb_of_free "$SRC_DIR"
    fi

    step bin_building_xbnc_as_it_takes "$owner"
    # The owner's own home and Rust folders, never those of whoever ran sudo.
    local clean=(env -u RUSTUP_HOME -u CARGO_HOME -u RUSTUP_TOOLCHAIN -u CARGO_TARGET_DIR HOME="$home")
    local run=("${clean[@]}")
    if [[ "$(id -un)" != "$owner" ]]; then
        if command -v runuser >/dev/null; then run=(runuser -u "$owner" -- "${clean[@]}"); else run=(sudo -u "$owner" -H "${clean[@]}"); fi
    fi
    (cd "$SRC_DIR" && "${run[@]}" "$cargo" build --release --locked) || die bin_the_build_failed
    BINARY="$SRC_DIR/target/release/xbncd"
}

source_version() { # the version of the code (Cargo.toml of the workspace)
    sed -n '/^\[workspace.package\]/,/^\[/{s/^version *= *"\([^"]*\)".*/\1/p}' "$SRC_DIR/Cargo.toml" | head -n1
}

built_is_current() { # target/release/xbncd exists and no source file is newer
    local built="$SRC_DIR/target/release/xbncd" newer
    [[ -x "$built" ]] || return 1
    newer="$(find "$SRC_DIR/crates" "$SRC_DIR/web/dist" "$SRC_DIR/locales" "$SRC_DIR/Cargo.toml" "$SRC_DIR/Cargo.lock" \
        -newer "$built" -type f -print -quit 2>/dev/null || true)"
    [[ -z "$newer" ]]
}

release_slug() { # owner/repo of a github.com origin, or nothing
    local url
    url="$(git -c safe.directory="$SRC_DIR" -C "$SRC_DIR" remote get-url origin 2>/dev/null || true)"
    url="${url%.git}"
    if [[ "$url" =~ ^https://github\.com/([A-Za-z0-9_.-]+)/([A-Za-z0-9_.-]+)/?$ || "$url" =~ ^git@github\.com:([A-Za-z0-9_.-]+)/([A-Za-z0-9_.-]+)$ ]]; then
        echo "${BASH_REMATCH[1]}/${BASH_REMATCH[2]}"
    fi
}

fetch() { # fetch URL FILE: https only, with a time limit
    if command -v curl >/dev/null; then
        curl -fsSL --proto '=https' --tlsv1.2 --connect-timeout 15 --max-time 300 -o "$2" "$1"
    elif command -v wget >/dev/null; then
        wget -q --https-only --timeout=60 -O "$2" "$1"
    else
        return 1
    fi
}

release_binary() { # prints the path of the checked ready-made binary of this release, or nothing
    local arch ver slug base tmp cache name g=(git -c safe.directory="$SRC_DIR" -C "$SRC_DIR")
    case "$(uname -m)" in
        x86_64|amd64) arch=x86_64 ;;
        aarch64|arm64) arch=aarch64 ;;
        *) return 0 ;;
    esac
    ver="$(source_version)"
    [[ -n "$ver" ]] || return 0
    command -v git >/dev/null || return 0
    "${g[@]}" rev-parse --git-dir >/dev/null 2>&1 || return 0
    "${g[@]}" tag --points-at HEAD 2>/dev/null | grep -qx "v$ver" || return 0
    "${g[@]}" diff --quiet HEAD -- 2>/dev/null || return 0
    slug="$(release_slug)"
    [[ -n "$slug" ]] || return 0
    command -v curl >/dev/null || command -v wget >/dev/null || return 0
    name="xbncd-linux-$arch"
    cache="${XBNC_BINARY_CACHE:-/var/cache/xbnc}/xbncd-$ver-linux-$arch"
    if [[ -x "$cache" && "$("$cache" --version 2>/dev/null)" == *" $ver"* ]]; then
        echo "$cache"
        return 0
    fi
    base="https://github.com/$slug/releases/download/v$ver"
    note 4 bin_downloading_the_release_binary "$ver" "$slug" >&2
    install -d -m 0755 "${cache%/*}" 2>/dev/null || true
    tmp="$(mktemp -d "${cache%/*}/.download.XXXXXX" 2>/dev/null || mktemp -d)"
    if fetch "$base/SHA256SUMS" "$tmp/SHA256SUMS"; then
        if grep -q " $name\$" "$tmp/SHA256SUMS"; then
            # The binary is a release asset (1.1.0 and later). If it does not
            # match, nothing else of this release is trusted.
            if ! { fetch "$base/$name" "$tmp/$name" \
                && (cd "$tmp" && grep " $name\$" SHA256SUMS | sha256sum -c --quiet - >/dev/null 2>&1); }; then
                rm -f "$tmp/$name"
            fi
        elif command -v unzip >/dev/null && grep -q " xbnc-$ver\.zip\$" "$tmp/SHA256SUMS" \
            && fetch "$base/xbnc-$ver.zip" "$tmp/xbnc-$ver.zip" \
            && (cd "$tmp" && grep " xbnc-$ver\.zip\$" SHA256SUMS | sha256sum -c --quiet - >/dev/null 2>&1) \
            && unzip -q -o "$tmp/xbnc-$ver.zip" "xbnc/bin/$name" "xbnc/bin/SHA256SUMS" -d "$tmp/z" 2>/dev/null \
            && (cd "$tmp/z/xbnc/bin" && grep " $name\$" SHA256SUMS | sha256sum -c --quiet - >/dev/null 2>&1); then
            mv "$tmp/z/xbnc/bin/$name" "$tmp/$name" # inside the .zip of the release (1.0.0)
        else
            rm -f "$tmp/$name"
        fi
    fi
    if [[ -f "$tmp/$name" ]]; then
        chmod 0755 "$tmp/$name"
        if [[ "$("$tmp/$name" --version 2>/dev/null)" == *" $ver"* ]]; then
            install -d -m 0755 "${cache%/*}"
            install -m 0755 "$tmp/$name" "$cache"
            rm -rf "$tmp"
            echo "$cache"
            return 0
        fi
    fi
    rm -rf "$tmp"
    note 4 bin_the_release_binary_could_not "$ver" >&2
    return 0
}

xbnc_get_binary() { # xbnc_get_binary FORCE_BUILD(0|1)
    local force="${1:-0}" ready built="$SRC_DIR/target/release/xbncd"
    if [[ -n "${BINARY:-}" ]]; then
        return 0
    fi
    if [[ "$force" == 1 ]]; then
        build_from_source
        return 0
    fi
    ready="$(ready_made_binary)"
    if [[ -n "$ready" ]] && ! { built_is_current && [[ "$built" -nt "$ready" ]]; }; then
        note 4 bin_using_the_ready_made_binary "${ready#"$SRC_DIR"/}"
        BINARY="$ready"
        return 0
    fi
    if built_is_current; then
        note 4 bin_using_the_built_binary_target
        BINARY="$built"
        return 0
    fi
    [[ -x "$built" ]] && note 4 bin_the_built_binary_is_older
    ready="$(release_binary)"
    if [[ -n "$ready" ]]; then
        note 4 bin_using_the_release_binary "$ready"
        BINARY="$ready"
        return 0
    fi
    build_from_source
}
