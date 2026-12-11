#!/bin/sh
# llamatron: a music program
# Copyright (C) 2026  Michael DeHaan
# SPDX-License-Identifier: GPL-3.0-or-later

# What it does: build llamatron's window: the page's type check and build, then the program with the window in the
# release profile, into src/target/release/llamatron-window
#
#     sh development/scripts/build_window.sh

set -eu
cd "$(dirname "$0")/../.."

page=src/ux/tauri/web
if [ ! -d "$page/node_modules" ]; then
    echo "The window's page needs its packages, which sh setup.sh installs." >&2
    exit 1
fi
npm --prefix "$page" run --silent check
npm --prefix "$page" run --silent build
PATH="$HOME/.cargo/bin:$PATH" cargo build --release --manifest-path src/Cargo.toml -p llamatron-ux-tauri
