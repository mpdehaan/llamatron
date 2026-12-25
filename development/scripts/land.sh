#!/bin/sh
# llamatron: a music program
# Copyright (C) 2026  Michael DeHaan
# SPDX-License-Identifier: GPL-3.0-or-later

# What it does: lands the branch it runs on onto main, the only way code reaches main, one landing at a time however
# many work lanes run: it takes the landing lock (the folder scratch/landing_lock in the repository's own folder, made
# by mkdir, which only one landing can make), waiting for another landing to finish for at most LOCK_WAIT_LIMIT
# seconds, or taking over the lock of one that was killed; rebases the branch onto main; runs the integration tests on
# what the branch then holds (development/scripts/check_before_commit.sh --everything), so that what lands is what was
# tested; moves main forward to the branch only if no other landing moved main since the rebase; and builds the release
# on main (sh build.sh).
# It removes its own lock however the landing ends, and never a lock another landing took. It refuses on main itself,
# with code not yet committed, and where the rebase meets a conflict, which is then resolved by hand and the landing
# run again; where main moved during the tests, it says so and stops, to be run again.

set -e
# Run from the top folder, the one above this script's folder's, wherever it is started from, so that a call by the
# full path of a worktree's own script lands that worktree's branch.
cd "$(dirname "$0")/../.."
. development/scripts/checked_files.sh
branch=$(git rev-parse --abbrev-ref HEAD)
if [ "$branch" = main ]; then
    echo 'land: run on the branch to land, not on main' >&2
    exit 1
fi
if [ -n "$(git status --porcelain -- $checked_files)" ]; then
    echo 'land: commit the code first: the integration tests read what the branch has committed' >&2
    exit 1
fi
# The folder main is checked out in: the repository's own folder, which holds the lock, moves forward to the branch
# and builds the release.
main_tree=$(git worktree list --porcelain | awk '/^worktree / { tree = substr($0, 10) } $0 == "branch refs/heads/main" { print tree }')

# One landing at a time. The lock folder holds the landing's branch and process id, so that a waiting landing can name
# it; a landing removes only the lock it took.
LOCK_WAIT_LIMIT=7200
LOCK_WAIT_STEP=30
lock="$main_tree/scratch/landing_lock"
owner="$lock/owner"
mkdir -p "$main_tree/scratch"
waited=0
# Take over the lock where the landing that made it no longer runs, killed before it could remove it. One landing at a
# time asks, by a folder beside the lock, so that a lock just taken over is not taken over again.
take_over_lock() {
    mkdir "${lock}_taking_over" 2>/dev/null || return 1
    maker=$(awk '{ print $NF }' "$owner" 2>/dev/null || true)
    if [ -n "$maker" ] && ! kill -0 "$maker" 2>/dev/null; then
        echo "land: the landing $(cat "$owner") was killed: taking its lock over"
        echo "$branch $$" > "$owner"
        taken=0
    else
        taken=1
    fi
    rmdir "${lock}_taking_over"
    return "$taken"
}
until mkdir "$lock" 2>/dev/null || take_over_lock; do
    holder=$(cat "$owner" 2>/dev/null || true)
    if [ "$waited" -ge "$LOCK_WAIT_LIMIT" ]; then
        echo "land: another landing ($holder) still holds $lock after ${LOCK_WAIT_LIMIT}s of waiting: land again once it ends" >&2
        exit 1
    fi
    echo "land: waiting for another landing ($holder) to end"
    sleep "$LOCK_WAIT_STEP"
    waited=$((waited + LOCK_WAIT_STEP))
done
release_lock() {
    rm -f "$owner"
    rmdir "$lock"
}
trap release_lock EXIT
trap 'exit 1' HUP INT TERM
echo "$branch $$" > "$owner"

# The branch is rebased onto main as it stands now, and main must still be there when the branch lands.
main_before=$(git rev-parse main)
if ! git rebase "$main_before"; then
    git rebase --abort
    echo 'land: the rebase onto main meets a conflict: resolve it by hand, then land again' >&2
    exit 1
fi
development/scripts/check_before_commit.sh --everything
if [ "$(git rev-parse main)" != "$main_before" ]; then
    echo 'land: main moved while the integration tests ran, so what was tested is not what would land: land again' >&2
    exit 1
fi
git -C "$main_tree" merge --ff-only "$branch"
cd "$main_tree"
sh build.sh
