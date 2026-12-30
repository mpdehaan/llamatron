#!/bin/sh
# llamatron: a music program
# Copyright (C) 2026  Michael DeHaan
# SPDX-License-Identifier: GPL-3.0-or-later

# What it does: on a Mac with Apple Silicon, builds for Intel the program that runs a plugin, for the plugins built for
# Intel alone, which macOS runs through Rosetta; anywhere else it builds nothing
#
#     sh development/scripts/build_intel_plugin_host.sh PROFILE [PACKAGE...]
#
# The program goes beside llamatron's own in the folder of a cargo profile, as src/target/release/llamatron-plugin-host-intel
# for the profile release, with an ad hoc signature, which names nobody. The packages named are built for Intel too, such
# as the test plugins, which the tests load. It needs Rust's support for Intel Macs, which sh setup.sh installs.

set -eu
# Run from the top folder, the one above this script's folder's, wherever it is started from.
cd "$(dirname "$0")/../.."

PROGRAM='llamatron-plugin-host'
INTEL='x86_64-apple-darwin'

if [ "$(uname -s)" != 'Darwin' ] || [ "$(sysctl -n hw.optional.arm64 2>/dev/null || echo 0)" != '1' ]; then
    echo 'No plugin program is built for Intel: only a Mac with Apple Silicon needs one.'
    exit 0
fi

profile="$1"
shift
packages="-p $PROGRAM"
for package in "$@"; do
    packages="$packages -p $package"
done
# Cargo's profile dev builds into the folder debug, and any other profile into the folder of its name.
folder="$profile"
[ "$profile" != 'dev' ] || folder='debug'

PATH="$HOME/.cargo/bin:$PATH"
if [ ! -d "$(rustc --print sysroot)/lib/rustlib/$INTEL" ]; then
    echo "Rust cannot build for Intel Macs here: run sh setup.sh, which installs what is missing." >&2
    exit 1
fi
# Each package is a word of its own.
# shellcheck disable=SC2086
cargo build --manifest-path src/Cargo.toml --target "$INTEL" --profile "$profile" --quiet $packages
mkdir -p "src/target/$folder"
# The linker signs only programs for Apple Silicon, and macOS signs no app that has an unsigned program inside it. The
# program is signed in a folder of its own and moved into its place whole, since a test may start it meanwhile.
work=$(mktemp -d "src/target/$folder/intel.XXXXXX")
trap 'rm -rf "$work"' EXIT
cp "src/target/$INTEL/$folder/$PROGRAM" "$work/$PROGRAM-intel"
codesign --force --sign - "$work/$PROGRAM-intel"
mv -f "$work/$PROGRAM-intel" "src/target/$folder/$PROGRAM-intel"
