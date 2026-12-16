#!/bin/sh
# llamatron: a music program
# Copyright (C) 2026  Michael DeHaan
# SPDX-License-Identifier: GPL-3.0-or-later

# What it does: raise llamatron's build number, in src/model/src/file/version.rs, with today's date and the time now.
#
#     sh development/scripts/bump_version.sh                 # 1.1.1 becomes 1.1.2
#     sh development/scripts/bump_version.sh --before-push   # the same, where Rust under src/ changed since the last
#                                                            # push and the version did not
#
# make -f Makefile.dev bump-now runs the first, and make -f Makefile.dev push the second, committing the bump before it
# runs every test: the version and the build date and time are raised once a push rather than with every commit. The
# version file is written whole from its template, development/scripts/templates/version.rs.template, never edited by
# hand or by a text replacement, since a replacement that matches nothing changes nothing and says nothing: two commits
# once went in without their bump that way.

set -eu
# Run from the top folder, the one above this script's folder's, wherever it is started from.
cd "$(dirname "$0")/../.."

VERSION_FILE='src/model/src/file/version.rs'
TEMPLATE='development/scripts/templates/version.rs.template'
PUSHED='origin/main'
# How a diff marks the line that sets a new version.
BUMPED_LINE='+pub const PROGRAM_VERSION: '

# The version the file sets, such as 1.1.22, refusing a file that sets none.
current=$(sed -n 's/^pub const PROGRAM_VERSION: &str = "\([0-9][0-9]*\.[0-9][0-9]*\.[0-9][0-9]*\)";$/\1/p' "$VERSION_FILE")
if [ -z "$current" ]; then
    echo "expected the version line in $VERSION_FILE" >&2
    exit 1
fi

# Write the version file anew from its template, its last number one higher and its build time now.
bump() {
    version="${current%.*}.$((${current##*.} + 1))"
    date=$(date '+%Y-%m-%d')
    time=$(date '+%H:%M')
    sed -e "s/\${version}/$version/" -e "s/\${date}/$date/" -e "s/\${time}/$time/" "$TEMPLATE" > "$VERSION_FILE"
    echo "version $version, built $date $time"
}

if [ "${1:-}" = '--before-push' ]; then
    # Only where what is to be pushed changes the program's Rust without already raising the version.
    if git diff --name-only "$PUSHED" HEAD | grep -q '^src/.*\.rs$' \
        && ! git diff --unified=0 "$PUSHED" HEAD -- "$VERSION_FILE" | grep -qF "$BUMPED_LINE"; then
        bump
    fi
else
    bump
fi
