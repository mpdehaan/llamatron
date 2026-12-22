#!/bin/sh
# llamatron: a music program
# Copyright (C) 2026  Michael DeHaan
# SPDX-License-Identifier: GPL-3.0-or-later
# What it does: lists the dead code, by crate: writes rust-analyzer's code index of the workspace into scratch/dead_code/,
# once, from the repository's top folder, so that it holds the development tools' crates too (src's workspace holds
# development/helper and development/checks), then reads it with llamatron-helper check-dead-code, which fails where an
# item nothing uses is kept by no table. Its log stands beside it. The index builds into a folder of its own,
# src/target/code_index (development/scripts/code_index.json), so that it runs beside the commit check's builds without
# waiting on them.
#
#     sh development/scripts/dead_code.sh [HELPER]   # the helper built, the release's by default
#
# The commit check runs it with its own build of the helper in the integration tests.

cd "$(dirname "$0")/../.." || exit 1
helper=${1:-src/target/release/llamatron-helper}
PATH="$HOME/.cargo/bin:$PATH"
out=scratch/dead_code
mkdir -p "$out" || exit 1

echo "Indexing the workspace"
rust-analyzer scip . --config-path development/scripts/code_index.json --output "$out/workspace.scip" \
    >"$out/workspace.log" 2>&1 || {
    echo "rust-analyzer could not index the workspace; see $out/workspace.log"
    exit 1
}

"$helper" check-dead-code "$out/workspace.scip"
