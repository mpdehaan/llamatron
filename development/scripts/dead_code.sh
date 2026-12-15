#!/bin/sh
# llamatron: a music program
# Copyright (C) 2026  Michael DeHaan
# SPDX-License-Identifier: GPL-3.0-or-later
# What it does: lists the dead code, by crate: writes rust-analyzer's code index of the workspace into scratch/dead_code/,
# with the development tools' crates indexed each on its own (the workspace's index leaves their files out), then
# reads the indexes with llamatron-helper check-dead-code. Its log of each index stands beside it.

cd "$(dirname "$0")/../.." || exit 1
PATH="$HOME/.cargo/bin:$PATH"
out=scratch/dead_code
mkdir -p "$out" || exit 1

for folder in src development/helper development/checks; do
    name=$(basename "$folder")
    echo "Indexing $folder"
    rust-analyzer scip "$folder" --output "$out/$name.scip" >"$out/$name.log" 2>&1 || {
        echo "rust-analyzer could not index $folder; see $out/$name.log"
        exit 1
    }
done

src/target/release/llamatron-helper check-dead-code "$out/src.scip" "$out/helper.scip" "$out/checks.scip"
