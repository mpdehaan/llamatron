#!/bin/sh
# llamatron: a music program
# Copyright (C) 2026  Michael DeHaan
# SPDX-License-Identifier: GPL-3.0-or-later

# What it does: prints the stamp of the files the commit check reads, as they stand on disk, tracked or not: the hash of
# the tree they would make, so that the commit script can tell whether the check passed on exactly these files.

set -e
cd "$(git rev-parse --show-toplevel)"
# The folders the commit check reads, the code, the examples, the frozen answers and the tools.
checked='src development examples py_legacy/frozen_test_data internal_tools python'
index=/tmp/claude/llamatron/stamp_index
mkdir -p /tmp/claude/llamatron
rm -f "$index"
# A scratch index, so that the real one is left as it is.
GIT_INDEX_FILE=$index git add -A -- $checked
GIT_INDEX_FILE=$index git write-tree
rm -f "$index"
