#!/bin/sh
# llamatron: a music program
# Copyright (C) 2026  Michael DeHaan
# SPDX-License-Identifier: GPL-3.0-or-later

# What it does: shows how llamatron's answer for one comparison step on one set differs from the answer the last commit
# gave, line by line. It is for a step whose approved answer is stored as a checksum alone, which says that the
# answer changed but not where: the last commit's llamatron is built in a scratch copy of the repository and run on the
# last commit's set, the working tree's llamatron is run on the working tree's set, and the two answers are compared.
#
#     development/scripts/show_answer_change.sh player examples/learning/08_tie.yml
#
# The set is named from the top folder. The first run builds the last commit's llamatron whole, which takes minutes;
# later runs build only what changed between commits.

set -e
cd "$(git rev-parse --show-toplevel)"
if [ $# -ne 2 ]; then
    echo "usage: development/scripts/show_answer_change.sh STEP SET" >&2
    exit 2
fi
step=$1
set_path=$2
scratch=/tmp/claude/llamatron/answer_change
last=$scratch/last_commit
mkdir -p "$scratch"
commit=$(git rev-parse HEAD)
# A scratch copy whose folder was cleared away is forgotten before it is made again.
git worktree prune
if [ -d "$last" ]; then
    git -C "$last" checkout --quiet --detach "$commit"
else
    git worktree add --quiet --detach "$last" "$commit"
fi
cargo build --manifest-path "$last/src/Cargo.toml" --release --quiet -p llamatron-compare
cargo build --manifest-path src/Cargo.toml --release --quiet -p llamatron-compare
LLAMATRON_COMPARER="$last/src/target/release/llamatron-compare" \
    .venv/bin/python development/scripts/compare_llamatron.py "$step" --print "$last/$set_path" > "$scratch/before.txt"
.venv/bin/python development/scripts/compare_llamatron.py "$step" --print "$set_path" > "$scratch/after.txt"
if diff -u "$scratch/before.txt" "$scratch/after.txt"; then
    echo "the answer is the same as the last commit's"
fi
