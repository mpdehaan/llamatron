#!/bin/sh
# llamatron: a music program
# Copyright (C) 2026  Michael DeHaan
# SPDX-License-Identifier: GPL-3.0-or-later

# What it does: build llamatron's window: the page's type check and build, its captured pages made from the tracker's
# own screens into scratch/window_captures, then the program with the window in the
# release profile, into src/target/release/llamatron-window; with --app, the program packaged as a Mac app instead, by
# Tauri's command-line tool from the page's packages, copied to scratch/llamatron.app, which git ignores
#
#     sh development/scripts/build_window.sh [--app]

set -eu
cd "$(dirname "$0")/../.."

page=src/ux/tauri/web
if [ ! -d "$page/node_modules" ]; then
    echo "The window's page needs its packages, which sh setup.sh installs." >&2
    exit 1
fi
npm --prefix "$page" run --silent check
npm --prefix "$page" run --silent build
# The captured pages the window opens on, made from the tracker's own screens into scratch/, which git leaves out.
PATH="$HOME/.cargo/bin:$PATH" cargo run --quiet --release --manifest-path src/Cargo.toml -p llamatron-ux-captures -- \
    scratch/window_captures
if [ "${1:-}" = "--app" ]; then
    (cd src/ux/tauri && PATH="$HOME/.cargo/bin:$PATH" web/node_modules/.bin/tauri build --bundles app)
    mkdir -p scratch
    ditto src/target/release/bundle/macos/llamatron.app scratch/llamatron.app
else
    PATH="$HOME/.cargo/bin:$PATH" cargo build --release --manifest-path src/Cargo.toml -p llamatron-ux-tauri
fi
