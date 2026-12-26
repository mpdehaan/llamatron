#!/bin/sh
# llamatron: a music program
# Copyright (C) 2026  Michael DeHaan
# SPDX-License-Identifier: GPL-3.0-or-later

# What it does: build llamatron's window: the page's type check and build, then the program with the window in the
# release profile, into src/target/release/llamatron; with --app, the program packaged as a Mac app instead, by
# Tauri's command-line tool from the page's packages, copied to scratch/llamatron.app, which git ignores; the options
# after --app go to Tauri's build, which development/scripts/build_download.sh gives the download's settings
#
#     sh development/scripts/build_window.sh [--app [TAURI'S OPTIONS]]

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
# the app has in its Contents/MacOS folder (tauri.conf.json's bundle.macOS.files).
PATH="$HOME/.cargo/bin:$PATH" cargo build --release --manifest-path src/Cargo.toml -p llamatron-plugin-host
programs=src/target/release
if [ "${1:-}" = "--app" ]; then
    shift
    programs=scratch/llamatron.app/Contents/MacOS
    (cd src/ux/tauri && PATH="$HOME/.cargo/bin:$PATH" web/node_modules/.bin/tauri build --bundles app "$@")
    # An app built before may have files that this one does not.
    rm -rf scratch/llamatron.app
    mkdir -p scratch
    ditto src/target/release/bundle/macos/llamatron.app scratch/llamatron.app
else
    PATH="$HOME/.cargo/bin:$PATH" cargo build --release --manifest-path src/Cargo.toml -p llamatron-ux-tauri
fi
for program in "$programs/llamatron" "$programs/llamatron-plugin-host"; do
    if [ ! -x "$program" ]; then
        echo "The build made no $program." >&2
        exit 1
    fi
done
