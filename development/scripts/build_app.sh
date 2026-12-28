#!/bin/sh
# llamatron: a music program
# Copyright (C) 2026  Michael DeHaan
# SPDX-License-Identifier: GPL-3.0-or-later

# What it does: packages llamatron's window as a Mac app, by Tauri's command-line tool from the page's packages, and
# copies it to scratch/llamatron.app, which git ignores
#
#     sh development/scripts/build_app.sh [TAURI'S OPTIONS]
#
# The page and the programs that run plugins, which the app has in its Contents/MacOS folder, are built first by the
# targets that run it, make build-app and make -f Makefile.dev build-download. The options go to Tauri's build, as
# development/scripts/build_download.sh gives the download's settings.
#
# Tauri builds its app with the features of a finished app, which make build's program does not have, so the app is
# compiled into a folder of its own, src/target/app/: in one folder, each of the two builds would compile the crates
# they share again after the other.

set -eu
# Run from the top folder, the one above this script's folder's, wherever it is started from.
cd "$(dirname "$0")/../.."

APP='scratch/llamatron.app'
INTEL_PROGRAM='llamatron-plugin-host-intel'

programs='llamatron llamatron-plugin-host'
if [ -x "src/target/release/$INTEL_PROGRAM" ]; then
    programs="$programs $INTEL_PROGRAM"
    set -- --config "{ \"bundle\": { \"macOS\": { \"files\": {
        \"MacOS/$INTEL_PROGRAM\": \"../../target/release/$INTEL_PROGRAM\" } } } }" "$@"
fi
target="$PWD/src/target/app"
(cd src/ux/tauri && CARGO_TARGET_DIR="$target" PATH="$HOME/.cargo/bin:$PATH" web/node_modules/.bin/tauri build --bundles app "$@")
# An app built before may have files that this one does not.
rm -rf "$APP"
mkdir -p scratch
ditto "$target/release/bundle/macos/llamatron.app" "$APP"
for program in $programs; do
    if [ ! -x "$APP/Contents/MacOS/$program" ]; then
        echo "The build made no $APP/Contents/MacOS/$program." >&2
        exit 1
    fi
done
