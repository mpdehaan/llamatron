#!/bin/sh
# llamatron: a music program
# Copyright (C) 2026  Michael DeHaan
# SPDX-License-Identifier: GPL-3.0-or-later

# What it does: remove everything the builds and the tools make and can make again: cargo's build folder (src/target/),
# the tools' caches (.cache/, tests/.cache/), the comparison tools' scratch folders, the examples' exports, Python's
# compiled files, the stray Python package folders an older install left in src/, the Finder's .DS_Store files, and
# everything in the scratch folder, its git worktrees removed through git so that git forgets them, their branches
# kept (3924 A); never output/, an older install's Python environment (.venv/) or a committed file. It refuses while a
# landing holds the landing lock. The next build starts from nothing.

set -eu
# Run from the top folder, the one above this script's, wherever it is started from.
cd "$(dirname "$0")/../.."

if [ -e scratch/landing_lock ]; then
    echo 'clean: a landing holds scratch/landing_lock; run again when it has finished' >&2
    exit 1
fi
git worktree list --porcelain | sed -n 's/^worktree //p' | while read -r tree; do
    case "$tree" in
        "$(pwd)"/scratch/*) git worktree remove --force "$tree" ;;
    esac
done
git worktree prune
rm -rf scratch

# Cargo never removes a build it has replaced, so its folder only grows until it is cleaned.
PATH="$HOME/.cargo/bin:$PATH" cargo clean --manifest-path src/Cargo.toml
rm -rf .cache tests/.cache .sample_profiles
rm -f examples/*.als examples/*.mid
rm -rf src/llamatron src/llamatron.egg-info
find . -path ./.venv -prune -o -type d -name __pycache__ -prune -exec rm -rf {} +
find . -path ./.venv -prune -o -type f -name .DS_Store -exec rm -f {} +
echo "cleaned: the build folder, the tools' caches, the examples' exports, the compiled files and the scratch folder"
