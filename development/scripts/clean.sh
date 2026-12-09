#!/bin/sh
# llamatron: a music program
# Copyright (C) 2026  Michael DeHaan
# SPDX-License-Identifier: GPL-3.0-or-later

# What it does: remove everything the builds and the tools make and can make again: cargo's build folder (src/target/),
# the tools' caches (.cache/, tests/.cache/), the comparison tools' scratch folders, the examples' exports, Python's
# compiled files, the stray Python package folders an older install left in src/, and the Finder's .DS_Store files;
# never output/, the tools' environment (.venv/) or a committed file. The next build starts from nothing.

set -eu
# Run from the top folder, the one above this script's, wherever it is started from.
cd "$(dirname "$0")/../.."

# Cargo never removes a build it has replaced, so its folder only grows until it is cleaned.
PATH="$HOME/.cargo/bin:$PATH" cargo clean --manifest-path src/Cargo.toml
rm -rf .cache tests/.cache .compare_screens .compare_screens_again .sample_profiles
rm -f examples/*.als examples/*.mid
rm -rf src/llamatron src/llamatron.egg-info
find . -path ./.venv -prune -o -type d -name __pycache__ -prune -exec rm -rf {} +
find . -path ./.venv -prune -o -type f -name .DS_Store -exec rm -f {} +
echo "cleaned: the build folder, the tools' caches, the examples' exports and the compiled files"
