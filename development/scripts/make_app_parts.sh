#!/bin/sh
# llamatron: a music program
# Copyright (C) 2026  Michael DeHaan
# SPDX-License-Identifier: GPL-3.0-or-later

# What it does: makes the parts of the downloadable Mac app that are not llamatron's own, in scratch/app_parts/, which
# git ignores: FluidSynth's library, built for Apple Silicon from its source, and the GeneralUser GS SoundFont it plays,
# with their licenses. development/scripts/build_download.sh runs it.
#
# Each part comes from its own project at one fixed version, and a download whose SHA-256 checksum is not the one
# written here is refused. FluidSynth is built with nothing that llamatron does not call (its sound card and MIDI
# drivers, its file formats, its shell), so that the library needs only the libraries every Mac has. The archives of its
# source stay in scratch/app_parts/sources/, since a release of llamatron offers them beside the app, as FluidSynth's
# license asks. Where the library is newer than this script, everything is made already, and nothing is done.

set -eu
# Run from the top folder, the one above this script's folder's, wherever it is started from.
cd "$(dirname "$0")/../.."

FLUIDSYNTH_VERSION='2.6.4'
FLUIDSYNTH_URL="https://github.com/FluidSynth/fluidsynth/archive/refs/tags/v$FLUIDSYNTH_VERSION.tar.gz"
FLUIDSYNTH_SHA256='ee31ce876b17ab2d0e65f8f53269e99994e9b0621bf870dfdd1d2da750a10f9f'
# GCE-Math, the headers FluidSynth calculates its tables with: the version FluidSynth names, which its archive leaves out.
GCEM_COMMIT='012ae73c6d0a2cb09ffe86475f5c6fba3926e200'
GCEM_URL="https://github.com/kthohr/gcem/archive/$GCEM_COMMIT.zip"
GCEM_SHA256='28159274c54e9640354852e172d10d88eb159f4e7f2fea42edbcd20105ed3526'
# GeneralUser GS 2.0.3, by its commit, since its project makes no releases.
GENERALUSER_URL='https://raw.githubusercontent.com/mrbumpy409/GeneralUser-GS/684543d5e5efaef08d02be50dcda8d552478fa60'
SOUNDFONT_SHA256='9575028c7a1f589f5770fccc8cff2734566af40cd26ed836944e9a5152688cfe'
SOUNDFONT_LICENSE_SHA256='7b32efefdf95ce38a043799f0659853ddc00fbaa14d8c50f0aca16b9b8b405be'

PARTS='scratch/app_parts'
LIBRARY='libfluidsynth.3.dylib'
# The first macOS for Apple Silicon.
OLDEST_MACOS='11.0'

if [ "$PARTS/$LIBRARY" -nt development/scripts/make_app_parts.sh ]; then
    echo "The app's parts are made."
    exit 0
fi
if ! command -v cmake >/dev/null 2>&1; then
    echo "Building FluidSynth needs CMake, which is not installed: brew install cmake" >&2
    exit 1
fi

# Downloads a file and refuses it where its checksum is not the expected one: its address, its checksum, where it goes.
download() {
    echo "Downloading $1"
    curl --fail --location --proto '=https' --silent --show-error --output "$3" "$1"
    if [ "$(shasum -a 256 "$3" | cut -d ' ' -f 1)" != "$2" ]; then
        rm "$3"
        echo "$1 is not the file expected: its checksum differs from the one in this script." >&2
        exit 1
    fi
}

# Unpacks an archive into a folder of parts, without the folder the archive itself has around its files.
unpack() {
    mkdir "$2"
    tar -xf "$1" --strip-components 1 -C "$2"
}

rm -rf "$PARTS"
mkdir -p "$PARTS/sources"
fluidsynth_source="$PARTS/sources/fluidsynth-$FLUIDSYNTH_VERSION.tar.gz"
gcem_source="$PARTS/sources/gcem-$GCEM_COMMIT.zip"
download "$FLUIDSYNTH_URL" "$FLUIDSYNTH_SHA256" "$fluidsynth_source"
download "$GCEM_URL" "$GCEM_SHA256" "$gcem_source"
download "$GENERALUSER_URL/GeneralUser-GS.sf2" "$SOUNDFONT_SHA256" "$PARTS/GeneralUser-GS.sf2"
download "$GENERALUSER_URL/documentation/LICENSE.txt" "$SOUNDFONT_LICENSE_SHA256" "$PARTS/GeneralUser-GS-LICENSE.txt"
unpack "$fluidsynth_source" "$PARTS/fluidsynth"
unpack "$gcem_source" "$PARTS/gcem"

# The options that FluidSynth turns on by default and llamatron does not use.
set --
for option in alsa aufile coreaudio coremidi dbus framework jack ladspa libsndfile midishare native-dls network openmp \
    oss pipewire pulseaudio readline sdl3 signalsmith; do
    set -- "$@" "-Denable-$option=off"
done
cmake -S "$PARTS/fluidsynth" -B "$PARTS/build" -DCMAKE_BUILD_TYPE=Release -DCMAKE_OSX_ARCHITECTURES=arm64 \
    "-DCMAKE_OSX_DEPLOYMENT_TARGET=$OLDEST_MACOS" "-DGCEM_INCLUDE_DIR=$PWD/$PARTS/gcem/include" "$@"
cmake --build "$PARTS/build" --target libfluidsynth --parallel
# The library is copied last, so that a run that failed before it is done again whole.
cp "$PARTS/build/src/$LIBRARY" "$PARTS/$LIBRARY"
