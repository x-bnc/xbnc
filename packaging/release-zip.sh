#!/usr/bin/env bash
# Builds the release .zip from a git tag:
#
#   packaging/release-zip.sh v1.1.9 DIR
#
# DIR holds the programs built from that tag (xbncd-linux-x86_64 and
# xbncd-linux-aarch64); the .zip is written there as xbnc-1.1.9.zip.
#
# The .zip has the files of the tag (git archive) in a folder "xbnc" and, in
# bin/, the two programs and SHA256SUMS with their checksums. The installer
# and update.sh use the program for the machine straight from bin/, after
# checking it against SHA256SUMS (scripts/binary.sh): installing or updating
# never builds on x86_64 or ARM, also when the .zip is unpacked over the
# folder of an older version. File dates are the date of the tag's commit,
# so the same tag always gives the same .zip.
# Used by .github/workflows/release.yml.
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
TAG="${1:?usage: $0 vX.Y.Z DIR}"
DIR="$(cd "${2:?usage: $0 vX.Y.Z DIR}" && pwd)"
[[ "$TAG" =~ ^v[0-9]+\.[0-9]+\.[0-9]+$ ]] || { echo "not a release tag: $TAG" >&2; exit 2; }
V="${TAG#v}"
command -v zip >/dev/null || { echo "zip is not installed" >&2; exit 1; }
g=(git -C "$ROOT")
"${g[@]}" rev-parse -q --verify "refs/tags/$TAG^{commit}" >/dev/null || { echo "no tag $TAG" >&2; exit 1; }
src_v="$("${g[@]}" show "$TAG:Cargo.toml" | sed -n '/^\[workspace.package\]/,/^\[/{s/^version *= *"\([^"]*\)".*/\1/p}' | head -n1)"
[[ "$src_v" == "$V" ]] || { echo "the tag is $TAG but its Cargo.toml says $src_v" >&2; exit 1; }
for a in x86_64 aarch64; do
    [[ -f "$DIR/xbncd-linux-$a" ]] || { echo "missing $DIR/xbncd-linux-$a" >&2; exit 1; }
done

work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
mkdir "$work/xbnc"
"${g[@]}" archive --format=tar "$TAG" | tar -x -C "$work/xbnc"
mkdir -p "$work/xbnc/bin"
for a in x86_64 aarch64; do
    install -m 0755 "$DIR/xbncd-linux-$a" "$work/xbnc/bin/xbncd-linux-$a"
done
(cd "$work/xbnc/bin" && sha256sum xbncd-linux-x86_64 xbncd-linux-aarch64) > "$work/xbnc/bin/SHA256SUMS"

# Same permissions, dates and order every time.
chmod -R u+rwX,go+rX,go-w "$work/xbnc"
epoch="$("${g[@]}" log -1 --format=%ct "$TAG^{commit}")"
find "$work/xbnc" -exec touch -h -d "@$epoch" {} +
out="$DIR/xbnc-$V.zip"
rm -f "$out"
(cd "$work" && find xbnc -print | LC_ALL=C sort | TZ=UTC zip -q -X -y -@ "$out")
echo "$out"
