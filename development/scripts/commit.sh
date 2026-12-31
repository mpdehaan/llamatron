#!/bin/sh
# llamatron: a music program
# Copyright (C) 2026  Michael DeHaan
# SPDX-License-Identifier: GPL-3.0-or-later

# What it does: commits the files named, and only those, with the message read from its input, as the last part of make
# -f Makefile.dev commit. Before that, llamatron-helper runs check-changes, or on main the whole check, on the files as
# they are now. Nothing is committed where it fails, or where another file that the check reads (checked_files in
# development/test_plan.yml) has changed and is not named. It commits in the copy of the repository it is in, so that a
# call by a worktree's full path commits in that worktree from any folder.
#
#     development/scripts/commit.sh FILE... <<'MESSAGE'
#     What the change does.
#     MESSAGE

set -e
# Run from the top folder, the one above this script's folder's, wherever it is started from, so that a call by the
# full path of a worktree's own script commits in that worktree.
cd "$(dirname "$0")/../.."
if [ "$#" = 0 ]; then
    echo 'commit: name each file to commit' >&2
    exit 2
fi
# The message stays on the standard input for git.
src/target/commit-check/llamatron-helper check-commit "$@" </dev/null
# Each named file is staged, its deletion too where it is gone from disk; one already staged as deleted is in neither
# the files nor the index, and the commit takes its deletion as it is.
for file in "$@"; do
    if [ -e "$file" ] || git ls-files --error-unmatch -- "$file" >/dev/null 2>&1; then
        git add --all -- "$file"
    fi
done
git commit -q -F - -- "$@"
git log --oneline -1
