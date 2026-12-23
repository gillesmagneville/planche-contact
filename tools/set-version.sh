#!/usr/bin/env bash
# SPDX-License-Identifier: GPL-3.0-only
#
# set-version.sh - sets the version of the project everywhere it is written,
# or checks that every place agrees with VERSION.
#
#   VERSION             the reference, for Linux and Windows (read by the
#                       Linux build scripts, by the Windows window and by
#                       the installer)
#   windows/Cargo.toml  [workspace.package] version, shared by the Rust programs
#   windows/Cargo.lock  the entries of these programs
#   README.md, README.fr.md   the download links
#   CHANGELOG.md, CHANGELOG.fr.md
#                       the [Unreleased] / [Non publié] section becomes the
#                       section of the version (dated today), and a new empty
#                       one is opened above it
#
# Usage: tools/set-version.sh X.Y.Z     (e.g. tools/set-version.sh 5.4.0)
#        tools/set-version.sh --check   (used by the CI on every build)
#
# Also run by linux/build-deb.sh when it is asked for a new version. Nothing
# is committed: review the change, then see CONTRIBUTING.md, "Publishing a
# release".

set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"
CRATES="planche-contact-engine planche-contact-verb planche-contact-menu"

cargo_toml_version() {
    awk '/^\[/ { p = ($0 == "[workspace.package]") }
        p && /^version = / { gsub(/"/, "", $3); print $3; exit }' windows/Cargo.toml
}
# The version of a crate's own entry in Cargo.lock.
cargo_lock_version() {
    awk -v crate="$1" '$0 == "name = \"" crate "\"" { ours = 1; next }
        ours && /^version = / { gsub(/"/, "", $3); print $3; exit } { ours = 0 }' windows/Cargo.lock
}
# The version of the "Latest stable release" link of a README.
readme_version() {
    grep -m1 -oE '\*\*(Latest stable release|Dernière version stable) ?: \[v[0-9]+\.[0-9]+\.[0-9]+\]' "$1" \
        | grep -oE '[0-9]+\.[0-9]+\.[0-9]+' || true
}

if [ "${1:-}" = "--check" ]; then
    version="$(tr -d '[:space:]' < VERSION)"
    status=0
    check() { # place, value
        if [ "$2" != "$version" ]; then
            echo "error: $1 says '$2', VERSION says '$version' (run tools/set-version.sh $version)" >&2
            status=1
        fi
    }
    check windows/Cargo.toml "$(cargo_toml_version)"
    for crate in $CRATES; do
        check "windows/Cargo.lock ($crate)" "$(cargo_lock_version "$crate")"
    done
    check README.md "$(readme_version README.md)"
    check README.fr.md "$(readme_version README.fr.md)"
    for f in CHANGELOG.md CHANGELOG.fr.md; do
        grep -qF "## [$version]" "$f" || { echo "error: $f has no section [$version]" >&2; status=1; }
    done
    [ $status -eq 0 ] && echo "Version $version: every place agrees."
    exit $status
fi

[ $# -eq 1 ] || { echo "usage: $0 X.Y.Z | --check" >&2; exit 2; }
NEW="$1"
[[ "$NEW" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]] || { echo "error: the version must look like 1.2.3" >&2; exit 1; }
OLD="$(tr -d '[:space:]' < VERSION)"
TODAY="$(date +%Y-%m-%d)"
old_re="${OLD//./\\.}"

echo "$NEW" > VERSION

awk -v v="$NEW" '/^\[/ { p = ($0 == "[workspace.package]") }
    p && /^version = / { print "version = \"" v "\""; next } { print }' \
    windows/Cargo.toml > windows/Cargo.toml.new && mv windows/Cargo.toml.new windows/Cargo.toml
awk -v v="$NEW" '
    /^name = "planche-contact-(engine|verb|menu)"$/ { ours = 1; print; next }
    ours && /^version = / { print "version = \"" v "\""; ours = 0; next }
    { ours = 0; print }' \
    windows/Cargo.lock > windows/Cargo.lock.new && mv windows/Cargo.lock.new windows/Cargo.lock

# READMEs: only the download lines name the version.
for f in README.md README.fr.md; do
    sed -i -E "/[Pp]lanche-[Cc]ontact[-_]$old_re|releases\/(tag|download)\/v$old_re/ s/(^|[^0-9.])$old_re([^0-9]|\$)/\1$NEW\2/g" "$f"
done

# CHANGELOGs: [Unreleased] becomes the section of the version.
for pair in "CHANGELOG.md|Unreleased" "CHANGELOG.fr.md|Non publié"; do
    f="${pair%%|*}"; label="${pair#*|}"
    if grep -qF "## [$NEW]" "$f"; then
        continue
    elif grep -qF "## [$label]" "$f"; then
        awk -v label="$label" -v v="$NEW" -v d="$TODAY" '
            !done && $0 == "## [" label "]" { print; print ""; print "## [" v "] - " d; done = 1; next }
            { print }' "$f" > "$f.new" && mv "$f.new" "$f"
    else
        echo "warning: $f has neither a [$label] nor a [$NEW] section: write it by hand" >&2
    fi
done

echo "Version $OLD -> $NEW. Now:"
echo "  - write or check the [$NEW] sections of CHANGELOG.md and CHANGELOG.fr.md;"
echo "  - tools/release-notes.sh $NEW   (the notes of the draft release)"
echo "  - tools/set-version.sh --check"
