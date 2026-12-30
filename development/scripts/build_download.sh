#!/bin/sh
# llamatron: a music program
# Copyright (C) 2026  Michael DeHaan
# SPDX-License-Identifier: GPL-3.0-or-later

# What it does: builds what a person downloads to install llamatron on an Apple Silicon Mac, the disk image
# output/download/llamatron.dmg, which git ignores, and checks it, opening no window
#
# make -f Makefile.dev build-download runs it, once the page, the programs that run plugins and the parts of the app that are
# not llamatron's own (development/scripts/make_app_parts.sh) are made.
#
# The disk image's window shows the app, an arrow to the Applications folder it is dragged to, and below them the demos
# and the credits. The app contains FluidSynth and its SoundFont, so that it plays General MIDI sounds with nothing else
# installed. It has an ad hoc signature, which names nobody, so that macOS asks a person to allow it once in Privacy &
# Security.
#
# The disk image is made by the script that Tauri's command-line tool writes for its own disk images, since Tauri has no
# setting for more files in one. The app built is also at scratch/llamatron.app, as make build-app's is.
#
# The arrangement of the disk image's window is saved in src/ux/tauri/disk_image/arrangement.ds_store, and every build
# copies it into the disk image as .DS_Store, the file in which Finder looks for it. The program dmgbuild wrote it from
# arrangement.json beside it, which has the window's size, its picture and the place of the middle of each icon; no
# build needs dmgbuild. Where an icon is added, renamed or moved, change arrangement.json, eject any disk named
# llamatron, and make the file again with these commands, which open no window:
#
#     python3 -m venv scratch/run/dmgbuild
#     scratch/run/dmgbuild/bin/pip install dmgbuild==1.6.5
#     scratch/run/dmgbuild/bin/dmgbuild -s src/ux/tauri/disk_image/arrangement.json llamatron scratch/run/dmgbuild/window.dmg
#     mkdir scratch/run/dmgbuild/disk
#     hdiutil attach -nobrowse -mountpoint scratch/run/dmgbuild/disk scratch/run/dmgbuild/window.dmg
#     cp scratch/run/dmgbuild/disk/.DS_Store src/ux/tauri/disk_image/arrangement.ds_store
#     hdiutil detach scratch/run/dmgbuild/disk
#     scratch/run/dmgbuild/bin/python -c "from ds_store import DSStore
#     store = DSStore.open('src/ux/tauri/disk_image/arrangement.ds_store', 'r+')
#     del store['.'][b'pBBk']
#     store.close()"
#
# The last command removes one of the two references to the picture that dmgbuild writes, a bookmark, which macOS finds
# only in the disk image it was made in. The other, an alias, it finds in every disk image named llamatron.

set -eu
# Run from the top folder, the one above this script's folder's, wherever it is started from.
cd "$(dirname "$0")/../.."

DOWNLOAD='output/download'
# What the disk image contains, put together first.
DISK='scratch/run/download_disk'
MAKE_DISK_IMAGE='src/target/app/release/bundle/dmg/bundle_dmg.sh'
WINDOW='src/ux/tauri/disk_image'

if [ "$(uname -sm)" != 'Darwin arm64' ]; then
    echo "The download is built on an Apple Silicon Mac." >&2
    exit 1
fi

version=$(sh development/scripts/program_version.sh)
# Under CI=true Tauri opens no window for the disk image of its own that it makes beside the script.
CI=true sh development/scripts/build_app.sh --bundles app,dmg \
    --config tauri.download.conf.json --config "{\"version\": \"$version\"}"

rm -rf "$DISK" "$DOWNLOAD"
mkdir -p "$DISK" "$DOWNLOAD"
ditto scratch/llamatron.app "$DISK/llamatron.app"
# The demos of the newest commit, without the files exported beside them on this computer.
git archive HEAD examples | tar -x -C "$DISK"
cp docs/CREDITS.md "$DISK/CREDITS.md"
ln -s /Applications "$DISK/Applications"
# --skip-jenkins asks nothing of Finder. --add-file also wants a place for an icon, which only Finder would use. The
# picture's name is the one dmgbuild gives it, by which the arrangement refers to it.
bash "$MAKE_DISK_IMAGE" --skip-jenkins --volname llamatron --volicon src/ux/tauri/icons/icon.icns \
    --add-file .background.png "$WINDOW/background.png" 0 0 \
    --add-file .DS_Store "$WINDOW/arrangement.ds_store" 0 0 \
    "$DOWNLOAD/llamatron.dmg" "$DISK"
rm -rf "$DISK"
sh development/scripts/check_download.sh
