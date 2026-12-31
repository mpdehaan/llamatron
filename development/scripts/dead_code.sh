#!/bin/sh
# llamatron: a music program
# Copyright (C) 2026  Michael DeHaan
# SPDX-License-Identifier: GPL-3.0-or-later
# What it does: lists the dead code, by crate: writes rust-analyzer's code index of the workspace into
# scratch/run/dead_code/, once, from the repository's top folder, so that it contains the development tools' crates too, which are in src's
# workspace, then reads it with llamatron-helper check-dead-code, which fails where an item nothing uses is listed in no
# table. Its log is beside it. The index builds into a folder of its own,
# src/target/code_index (development/scripts/code_index.json), so that it replaces nothing that another build made.
#
#     sh development/scripts/dead_code.sh
#
# make -f Makefile.dev unused-code-scan runs it, once the helper is built, only when a person asks for it.

cd "$(dirname "$0")/../.." || exit 1
PATH="$HOME/.cargo/bin:$PATH"
out=scratch/run/dead_code
mkdir -p "$out" || exit 1

echo "Indexing the workspace"
rust-analyzer scip . --config-path development/scripts/code_index.json --output "$out/workspace.scip" \
    >"$out/workspace.log" 2>&1 || {
    echo "rust-analyzer could not index the workspace; see $out/workspace.log"
    exit 1
}

src/target/commit-check/llamatron-helper check-dead-code "$out/workspace.scip"
