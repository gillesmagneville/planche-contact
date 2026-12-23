#!/usr/bin/env bash
# SPDX-License-Identifier: GPL-3.0-only
#
# draft-release.sh - prepares the DRAFT release vVERSION with the given
# files; run by the CI on the merge of a release pull request, by hand on main,
# or on a v* tag. The maintainer
# reviews the draft on the Releases page, tries the program, then publishes
# it: publishing creates the tag (when it was not pushed) and makes the
# release public. Nothing is ever published from here.
#
#   - a published release vVERSION already exists: nothing is changed;
#   - a draft vVERSION exists: it is replaced (new files, notes and commit),
#     so the draft always matches the latest release build;
#   - otherwise: a new draft is created.
#
# On a tag push, the tag must equal vVERSION. The notes come from
# tools/release-notes.sh, which fails if a CHANGELOG section is missing.
#
# Usage: tools/draft-release.sh "TITLE" FILE...
# Needs: GH_TOKEN, GITHUB_REPOSITORY, GITHUB_SHA, GITHUB_REF_TYPE, GITHUB_REF_NAME

set -euo pipefail
[ $# -ge 2 ] || { echo "usage: $0 TITLE FILE..." >&2; exit 2; }
title="$1"; shift
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
version="$(tr -d '[:space:]' < "$root/VERSION")"
tag="v$version"

if [ "${GITHUB_REF_TYPE:-}" = tag ] && [ "$GITHUB_REF_NAME" != "$tag" ]; then
    echo "error: the tag $GITHUB_REF_NAME does not match VERSION ($version)" >&2
    exit 1
fi

bash "$root/tools/release-notes.sh" "$version" > release-notes.md

# Drafts are not found by tag name (their tag does not exist yet): look for
# the release in the list, drafts included.
existing="$(gh api "repos/$GITHUB_REPOSITORY/releases?per_page=100" \
    --jq ".[] | select(.tag_name == \"$tag\") | \"\(.id) \(.draft)\"" | head -n 1)"

if [ -n "$existing" ]; then
    id="${existing% *}"; draft="${existing#* }"
    if [ "$draft" != true ]; then
        echo "Release $tag is already published: nothing to do."
        exit 0
    fi
    echo "Replacing the draft release $tag with this build."
    gh api -X DELETE "repos/$GITHUB_REPOSITORY/releases/$id" > /dev/null
fi

if [ "${GITHUB_REF_TYPE:-}" = tag ]; then
    gh release create "$tag" "$@" --draft --verify-tag \
        --title "$title $tag" --notes-file release-notes.md
else
    gh release create "$tag" "$@" --draft --target "$GITHUB_SHA" \
        --title "$title $tag" --notes-file release-notes.md
fi
echo "Draft release $tag ready: review it on the Releases page, then publish it."
