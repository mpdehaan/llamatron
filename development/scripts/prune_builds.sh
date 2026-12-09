#!/bin/sh
# llamatron: a music program
# Copyright (C) 2026  Michael DeHaan
# SPDX-License-Identifier: GPL-3.0-or-later

# What it does: remove every build in src/target/ that no build has used for a day, keeping the ones in use, so that the
# build folder stops growing (cargo-sweep); where cargo-sweep is missing it says how to install it and changes nothing
#
#     sh development/scripts/prune_builds.sh
#
# Cargo never removes a build it has replaced: each change to a crate's dependencies leaves a whole new copy of that
# crate and every crate above it. commit.sh runs this after each commit, and the push runs it last.

set -eu
cd "$(dirname "$0")/../.."

if [ -x "$HOME/.cargo/bin/cargo" ]; then
    PATH="$HOME/.cargo/bin:$PATH"
fi
# How many days a build may go unused before it is removed.
UNUSED_DAYS=1

if ! command -v cargo-sweep >/dev/null 2>&1; then
    echo "prune: cargo-sweep is not installed, so old builds stay: run sh development/scripts/install_check_tools.sh"
    exit 0
fi
cargo sweep --time "$UNUSED_DAYS" src
