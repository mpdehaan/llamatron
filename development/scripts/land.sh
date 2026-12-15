#!/bin/sh
# llamatron: a music program
# Copyright (C) 2026  Michael DeHaan
# SPDX-License-Identifier: GPL-3.0-or-later

# What it does: lands the branch it runs on onto main, the only way code reaches main: the integration tests on what
# the branch has committed (development/scripts/check_before_commit.sh --everything), then the branch rebased onto
# main, main moved forward to it, and the release built on main (sh build.sh). It refuses on main itself, with code
# not yet committed, and where the rebase meets a conflict, which is then resolved by hand and the landing run again.

set -e
cd "$(git rev-parse --show-toplevel)"
branch=$(git rev-parse --abbrev-ref HEAD)
if [ "$branch" = main ]; then
    echo 'land: run on the branch to land, not on main' >&2
    exit 1
fi
if [ -n "$(git status --porcelain -- src development examples)" ]; then
    echo 'land: commit the code first: the integration tests read what the branch has committed' >&2
    exit 1
fi
development/scripts/check_before_commit.sh --everything
if ! git rebase main; then
    git rebase --abort
    echo 'land: the rebase onto main meets a conflict: resolve it by hand, then land again' >&2
    exit 1
fi
# The folder main is checked out in, which moves forward to the branch.
main_tree=$(git worktree list --porcelain | awk '/^worktree / { tree = substr($0, 10) } $0 == "branch refs/heads/main" { print tree }')
git -C "$main_tree" merge --ff-only "$branch"
cd "$main_tree"
sh build.sh
