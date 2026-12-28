#!/bin/sh
# llamatron: a music program
# Copyright (C) 2026  Michael DeHaan
# SPDX-License-Identifier: GPL-3.0-or-later

# What it does: makes the record of the window of main's newest commit once, into scratch/records/main_<commit> in
# the repository's own folder, so that every work lane holds its own record to one record of main, made once for each
# commit of main. It records in the one worktree kept at main, scratch/worktrees/before (made the first time, its
# page's packages installed), brought to main's newest commit, with that worktree's llamatron-helper, built with every
# test program of the record as the commit check builds them (commit-check), and with the test plugins built for Intel,
# which the tests load. A record of the commit already made is left as it is; a record that fails leaves nothing under
# the commit's name, so that the next run makes it again.
#
#     sh development/scripts/record_main.sh
#
# A work lane records itself after its check, with the helper the check built, from any folder, -C naming its
# worktree:
#     scratch/worktrees/LANE/src/target/commit-check/llamatron-helper -C scratch/worktrees/LANE record-window FOLDER

set -eu
# Run from the top folder, the one above this script's folder's, wherever it is started from.
cd "$(dirname "$0")/../.."
# The folder main is checked out in: the repository's own folder, which holds the records and the worktrees.
top=$(git worktree list --porcelain | awk '/^worktree / { tree = substr($0, 10) } $0 == "branch refs/heads/main" { print tree }')
cd "$top"
tree=scratch/worktrees/before
commit=$(git rev-parse --short=9 main)
record="$top/scratch/records/main_$commit"
if [ -d "$record" ]; then
    echo "record main: $record is made already"
    exit 0
fi
if [ ! -d "$tree" ]; then
    git worktree add --detach "$tree" main
fi
git -C "$tree" switch --detach main
# The page's packages, installed from its lock file where npm finds one missing or at another version, as in a new
# worktree, for the tours' build of the page.
page="$tree/src/ux/tauri/web"
if ! npm --prefix "$page" ls --silent >/dev/null 2>&1; then
    npm --prefix "$page" ci --no-audit --no-fund --loglevel=error
fi
# The page first, which the window's program embeds, then every crate and every test program in one build, with the
# features the check and the record build them with: the helper built alone has other features, so that every crate it
# uses would be compiled a second time for the record.
make -C "$tree" -s -f Makefile.dev page-for-tests
cargo build --manifest-path "$tree/src/Cargo.toml" --workspace --all-targets --profile commit-check \
    --features llamatron-ux-tauri/end-to-end --quiet
sh "$tree/development/scripts/build_intel_plugin_host.sh" commit-check llamatron-test-plugins
making="$record.making"
"$tree/src/target/commit-check/llamatron-helper" -C "$tree" record-window "$making"
mv "$making" "$record"
echo "record main: $record"
