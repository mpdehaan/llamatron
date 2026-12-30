#!/bin/sh
# llamatron: a music program
# Copyright (C) 2026  Michael DeHaan
# SPDX-License-Identifier: GPL-3.0-or-later

# What it does: checks the download in output/download/ as a person uses it, opening no window and playing no sound:
# development/scripts/build_download.sh runs it last.
#
# - The disk image has the app, a link to the Applications folder, the demos and the credits; and the app has llamatron's
#   version, the same credits and the license of each part, as their licenses ask.
# - The disk image has the saved arrangement of its window and the window's picture, and the arrangement has a place for
#   each thing a person sees in the window.
# - Everything in the app is signed ad hoc, without the hardened runtime, under which macOS would refuse to load
#   FluidSynth and plugins into it; is built for Apple Silicon, but the program that runs plugins built for Intel, which
#   is built for Intel; and needs no library that a Mac does not have.
# - The app, copied out of the disk image, exports the demo of Pachelbel's Canon, copied out of it too, as a WAV file
#   with sound in it. It runs with an empty home folder and no program in reach but the system's, and the FluidSynth
#   library it loads must be its own, also on a computer that has FluidSynth installed.

set -eu
# Run from the top folder, the one above this script's folder's, wherever it is started from.
cd "$(dirname "$0")/../.."

DOWNLOAD='output/download'
CHECK='scratch/run/download_check'
DEMO='examples/learning/02_pachelbel.yml'
LICENSES='llamatron FluidSynth GCE-Math GCE-Math-NOTICE GeneralUser-GS'
APP_LIBRARY='llamatron.app/Contents/Frameworks/libfluidsynth'
WINDOW='src/ux/tauri/disk_image'

fail() {
    echo "check download: $1" >&2
    exit 1
}

# Standard input as hexadecimal digits on one line.
to_hex() {
    xxd -p | tr -d '\n'
}

rm -rf "$CHECK"
mkdir -p "$CHECK/disk" "$CHECK/home" "$CHECK/wav"

hdiutil attach -quiet -readonly -nobrowse -noautoopen -mountpoint "$CHECK/disk" "$DOWNLOAD/llamatron.dmg"
trap 'hdiutil detach -quiet "$CHECK/disk"' EXIT
[ "$(readlink "$CHECK/disk/Applications")" = '/Applications' ] || fail 'the disk image has no link to Applications'
cmp -s docs/CREDITS.md "$CHECK/disk/CREDITS.md" || fail 'the disk image does not have the credits'
cmp -s "$WINDOW/arrangement.ds_store" "$CHECK/disk/.DS_Store" || fail 'the disk image does not have the arrangement'
cmp -s "$WINDOW/background.png" "$CHECK/disk/.background.png" || fail "the disk image does not have the window's picture"
# In the arrangement an icon's place is the length of its name in four bytes, the name in UTF-16, and Ilocblob.
arrangement=$(to_hex < "$CHECK/disk/.DS_Store")
for shown in "$CHECK/disk"/*; do
    name=$(basename "$shown")
    name_in_hex=$(printf '%s' "$name" | iconv -t UTF-16BE | to_hex)
    place=$(printf '%08x' "${#name}")$name_in_hex$(printf 'Ilocblob' | to_hex)
    case "$arrangement" in
        *"$place"*) ;;
        *) fail "the arrangement has no place for $name: build_download.sh says how to make it again" ;;
    esac
done
ditto "$CHECK/disk/llamatron.app" "$CHECK/llamatron.app"
ditto "$CHECK/disk/examples" "$CHECK/examples"
contents="$CHECK/llamatron.app/Contents"
cmp -s docs/CREDITS.md "$contents/Resources/CREDITS.md" || fail 'the app does not have the credits'
for license in $LICENSES; do
    [ -s "$contents/Resources/licenses/$license.txt" ] || fail "the app does not have the license $license.txt"
done

version=$(sh development/scripts/program_version.sh)
app_version=$(plutil -extract CFBundleShortVersionString raw "$contents/Info.plist")
[ "$app_version" = "$version" ] || fail "the app's version is $app_version, not $version"
plutil -extract NSMicrophoneUsageDescription raw "$contents/Info.plist" >/dev/null ||
    fail 'the app does not say why it asks for the sound inputs'

INTEL_PROGRAM="$contents/MacOS/llamatron-plugin-host-intel"
[ -x "$INTEL_PROGRAM" ] || fail 'the app does not have the program that runs plugins built for Intel'
codesign --verify --deep --strict "$CHECK/llamatron.app" || fail "the app's signature is not valid"
for code in "$contents"/MacOS/* "$contents"/Frameworks/*; do
    flags=$(codesign --display --verbose "$code" 2>&1 | sed -n 's/.* flags=\([^ ]*\) .*/\1/p')
    case "$flags" in
        *runtime*) fail "$code has the hardened runtime ($flags)" ;;
        *adhoc*) ;;
        *) fail "$code has no ad hoc signature ($flags)" ;;
    esac
    case "$code" in
        "$INTEL_PROGRAM") processor='x86_64' ;;
        *) processor='arm64' ;;
    esac
    [ "$(lipo -archs "$code")" = "$processor" ] || fail "$code is not built for $processor alone"
    # The first line names the file, and a library's second line is its own name.
    needed=$(otool -L "$code" | sed 1d | awk '{ print $1 }' | grep -v "^/usr/lib/\|^/System/\|/$(basename "$code")\$" || true)
    [ -z "$needed" ] || fail "$code needs $needed, which a Mac may not have"
done

env -i HOME="$PWD/$CHECK/home" PATH=/usr/bin:/bin DYLD_PRINT_LIBRARIES=1 \
    "$contents/MacOS/llamatron" "$CHECK/$DEMO" --to wav --out "$CHECK/wav" 2> "$CHECK/loaded.txt" \
    || fail "the app did not export the demo: $(tail -1 "$CHECK/loaded.txt")"
loaded=$(grep 'libfluidsynth' "$CHECK/loaded.txt" || true)
[ -n "$loaded" ] || fail 'the export loaded no FluidSynth'
[ -z "$(echo "$loaded" | grep -v "$APP_LIBRARY")" ] || fail "the export loaded another FluidSynth: $loaded"
wav=$(find "$CHECK/wav" -name '*.wav')
[ -f "$wav" ] || fail 'the export wrote no WAV file'
# Silence is bytes of zero: a file with sound has few.
all_bytes=$(wc -c < "$wav")
sound_bytes=$(LC_ALL=C tr -d '\000' < "$wav" | wc -c)
[ "$((sound_bytes * 2))" -gt "$all_bytes" ] || fail "the export of the demo is silent"
echo "The download is in $DOWNLOAD/, and the app in it exports a demo with its own FluidSynth."
