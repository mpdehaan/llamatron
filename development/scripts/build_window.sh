#!/bin/sh
# llamatron: a music program
# Copyright (C) 2026  Michael DeHaan
# SPDX-License-Identifier: GPL-3.0-or-later

# What it does: build llamatron's window: the page's type check and build, then the program with the window in the
# release profile, into src/target/release/llamatron; with --app, the program packaged as a Mac app instead, by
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
# The program that runs each plugin in a process of its own, which llamatron finds beside its own program, and which
# the app carries in its Contents/MacOS folder (tauri.conf.json's bundle.macOS.files).
PATH="$HOME/.cargo/bin:$PATH" cargo build --release --manifest-path src/Cargo.toml -p llamatron-plugin-host
if [ "${1:-}" = "--app" ]; then
    (cd src/ux/tauri && PATH="$HOME/.cargo/bin:$PATH" web/node_modules/.bin/tauri build --bundles app)
    mkdir -p scratch
    ditto src/target/release/bundle/macos/llamatron.app scratch/llamatron.app
else
    PATH="$HOME/.cargo/bin:$PATH" cargo build --release --manifest-path src/Cargo.toml -p llamatron-ux-tauri
fi
for program in src/target/release/llamatron src/target/release/llamatron-plugin-host; do
    if [ "${1:-}" = "--app" ]; then
        program="scratch/llamatron.app/Contents/MacOS/$(basename "$program")"
    fi
    if [ ! -x "$program" ]; then
        echo "The build made no $program." >&2
        exit 1
    fi
done
