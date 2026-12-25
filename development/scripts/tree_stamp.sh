#!/bin/sh
# llamatron: a music program
# Copyright (C) 2026  Michael DeHaan
# SPDX-License-Identifier: GPL-3.0-or-later

# What it does: prints the stamp of the files the commit check reads, as they stand on disk, tracked or not: the hash of
# the tree they would make, so that the commit script can tell whether the check passed on exactly these files.

set -e
# Run from the top folder, the one above this script's folder's, wherever it is started from.
cd "$(dirname "$0")/../.."
. development/scripts/checked_files.sh
index=scratch/stamp_index
mkdir -p scratch
rm -f "$index"
# A scratch index, so that the real one is left as it is.
GIT_INDEX_FILE=$index git add -A -- $checked_files
GIT_INDEX_FILE=$index git write-tree
rm -f "$index"
