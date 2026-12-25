#!/bin/sh
# llamatron: a music program
# Copyright (C) 2026  Michael DeHaan
# SPDX-License-Identifier: GPL-3.0-or-later

# What it does: commits the files named, and only those, with the message read from its input; where any of them is
# one the commit check reads (development/scripts/checked_files.sh), it refuses unless
# development/scripts/check_before_commit.sh passed on the files exactly as they stand now: its functional tests on a
# branch other than main, its integration tests on main. It commits in the copy of the repository it lies in, so that a
# call by a worktree's full path, such as scratch/worktrees/lane2/development/scripts/commit.sh from the main checkout's
# top folder, commits in that worktree from any folder.
#
#     development/scripts/commit.sh FILE... <<'MESSAGE'
#     What the change does.
#     MESSAGE

set -e
# Run from the top folder, the one above this script's folder's, wherever it is started from, so that a call by the
# full path of a worktree's own script commits in that worktree.
cd "$(dirname "$0")/../.."
. development/scripts/checked_files.sh
if [ "$#" = 0 ]; then
    echo 'commit: name each file to commit' >&2
    exit 2
fi
# The stamp the commit check leaves where it passes, its level first.
passed=scratch/check_passed_stamp
# The documents for developers stand beside the tools and are documents still, committed as any other.
code=$(for file in "$@"; do
    for checked in $checked_files; do
        case "$file" in
            (development/developer_docs/*) ;;
            ("$checked"|"$checked"/*) echo "$file" ;;
        esac
    done
done)
if [ -n "$code" ]; then
    now=$(sh development/scripts/tree_stamp.sh)
    case "$(git rev-parse --abbrev-ref HEAD) $(cat "$passed" 2>/dev/null || true)" in
        "main integration $now") passes=yes ;;
        "main "*) passes=no ;;
        *" functional $now"|*" integration $now") passes=yes ;;
        *) passes=no ;;
    esac
    if [ "$passes" = no ]; then
        echo 'commit: the commit check has not passed on these files as they stand: run development/scripts/check_before_commit.sh' >&2
        exit 1
    fi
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
