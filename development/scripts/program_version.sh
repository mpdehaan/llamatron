#!/bin/sh
# llamatron: a music program
# Copyright (C) 2026  Michael DeHaan
# SPDX-License-Identifier: GPL-3.0-or-later

# What it does: prints llamatron's version, such as 1.1.22, as PROGRAM_VERSION in src/model/src/file/version.rs sets
# it, for the scripts that raise it or name what they make by it; fails where the file sets none.

set -eu
# Run from the top folder, the one above this script's folder's, wherever it is started from.
cd "$(dirname "$0")/../.."

VERSION_FILE='src/model/src/file/version.rs'

version=$(sed -n 's/^pub const PROGRAM_VERSION: &str = "\([0-9][0-9]*\.[0-9][0-9]*\.[0-9][0-9]*\)";$/\1/p' "$VERSION_FILE")
if [ -z "$version" ]; then
    echo "expected the version line in $VERSION_FILE" >&2
    exit 1
fi
echo "$version"
