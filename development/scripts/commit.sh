#!/bin/sh
# llamatron: a music program
# Copyright (C) 2026  Michael DeHaan
# SPDX-License-Identifier: GPL-3.0-or-later

# What it does: commits the files named, and only those, with the message read from its input, as the last part of make
# -f Makefile.dev commit. On main, where any of them is one the check reads (checked_files in
# development/test_plan.yml), it refuses unless llamatron-helper says that the whole check passed on the files exactly
# as they are now. On another branch it refuses nothing, since a landing checks what reaches main. It commits in the
# copy of the repository it is in, so that a call by a worktree's full path commits in that worktree from any folder.
#
#     development/scripts/commit.sh FILE... <<'MESSAGE'
#     What the change does.
#     MESSAGE

set -e
# Run from the top folder, the one above this script's folder's, wherever it is started from, so that a call by the
# full path of a worktree's own script commits in that worktree.
cd "$(dirname "$0")/../.."
checked_files=$(sed -n 's/^checked_files: &checked_files \[\(.*\)\]$/\1/p' development/test_plan.yml | tr -d ',')
if [ -z "$checked_files" ]; then
    echo 'commit: development/test_plan.yml names no checked_files on a line of its own' >&2
    exit 1
fi
if [ "$#" = 0 ]; then
    echo 'commit: name each file to commit' >&2
    exit 2
fi
# The documents for developers are in the tools' folder and are committed as any other document.
code=$(for file in "$@"; do
    for checked in $checked_files; do
        case "$file" in
            (development/developer_docs/*) ;;
            ("$checked"|"$checked"/*) echo "$file" ;;
        esac
    done
done)
if [ -n "$code" ] && [ "$(git rev-parse --abbrev-ref HEAD)" = main ] &&
    ! src/target/commit-check/llamatron-helper passed; then
    echo 'commit: the check has not passed on these files as they are now: run make -f Makefile.dev check' >&2
    exit 1
fi
# Each named file is staged, its deletion too where it is gone from disk; one already staged as deleted is in neither
# the files nor the index, and the commit takes its deletion as it is.
for file in "$@"; do
    if [ -e "$file" ] || git ls-files --error-unmatch -- "$file" >/dev/null 2>&1; then
        git add --all -- "$file"
    fi
done
git commit -q -F - -- "$@"
git log --oneline -1
# The builds a newer build of the same thing replaced go, so that the build folder stops growing; a commit of no code
# leaves no build behind, so it removes none.
if [ -n "$code" ]; then
    sh development/scripts/prune_builds.sh
fi
