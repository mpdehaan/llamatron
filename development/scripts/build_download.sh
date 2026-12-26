#!/bin/sh
# llamatron: a music program
# Copyright (C) 2026  Michael DeHaan
# SPDX-License-Identifier: GPL-3.0-or-later

# What it does: builds what a person downloads to install llamatron on an Apple Silicon Mac, into output/download/,
# which git ignores, and checks it:
#
#     sh development/scripts/build_download.sh                  # as make -f Makefile.dev download runs it
#     sh development/scripts/build_download.sh --skip-window    # opening no window
#
# - llamatron.dmg, the disk image whose window shows the app, an arrow to the Applications folder it is dragged to, and
#   below them the demos and the credits. The app contains FluidSynth and its SoundFont
#   (development/scripts/make_app_parts.sh), so that it plays General MIDI sounds with nothing else installed. It has an
#   ad hoc signature, which names nobody, so that macOS asks a person to allow it once in Privacy & Security.
# - the archives of the source of the FluidSynth library inside the app, for the release.
#
# The disk image is made by the script that Tauri's command-line tool writes for its own disk images, since Tauri has no
# setting for more files in one. Its window is arranged by Finder, which opens it for a few seconds; --skip-window
# leaves it unarranged. The app built is also at scratch/llamatron.app, as make build-app's is.

set -eu
# Run from the top folder, the one above this script's folder's, wherever it is started from.
cd "$(dirname "$0")/../.."

DOWNLOAD='output/download'
# What the disk image contains, put together first.
DISK='scratch/download_disk'
MAKE_DISK_IMAGE='src/target/release/bundle/dmg/bundle_dmg.sh'
# The window's picture, and the size it is drawn for.
BACKGROUND='src/ux/tauri/disk_image/background.png'
WINDOW_WIDTH=660
WINDOW_HEIGHT=500
# The middle of each icon in the window: the arrow is between the first row's two.
LEFT=180
RIGHT=480
FIRST_ROW=150
SECOND_ROW=340

if [ "$(uname -sm)" != 'Darwin arm64' ]; then
    echo "The download is built on an Apple Silicon Mac." >&2
    exit 1
fi
arranging=''
if [ "${1:-}" = '--skip-window' ]; then
    arranging='--skip-jenkins'
fi

sh development/scripts/make_app_parts.sh
version=$(sh development/scripts/program_version.sh)
# Under CI=true Tauri opens no window for the disk image of its own that it makes beside the script.
CI=true sh development/scripts/build_window.sh --app --bundles app,dmg \
    --config tauri.download.conf.json --config "{\"version\": \"$version\"}"

rm -rf "$DISK" "$DOWNLOAD"
mkdir -p "$DISK" "$DOWNLOAD"
ditto scratch/llamatron.app "$DISK/llamatron.app"
# The demos of the newest commit, without the files exported beside them on this computer.
git archive HEAD examples | tar -x -C "$DISK"
cp docs/CREDITS.md "$DISK/CREDITS.md"
bash "$MAKE_DISK_IMAGE" $arranging --volname llamatron --volicon src/ux/tauri/icons/icon.icns \
    --background "$BACKGROUND" --window-size "$WINDOW_WIDTH" "$WINDOW_HEIGHT" \
    --icon llamatron.app "$LEFT" "$FIRST_ROW" --hide-extension llamatron.app \
    --app-drop-link "$RIGHT" "$FIRST_ROW" \
    --icon examples "$LEFT" "$SECOND_ROW" --icon CREDITS.md "$RIGHT" "$SECOND_ROW" \
    "$DOWNLOAD/llamatron.dmg" "$DISK"
rm -rf "$DISK"
cp scratch/app_parts/sources/* "$DOWNLOAD/"
sh development/scripts/check_download.sh
