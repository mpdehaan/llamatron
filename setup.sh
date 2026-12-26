#!/bin/sh
# llamatron: a music program
# Copyright (C) 2026  Michael DeHaan
# SPDX-License-Identifier: GPL-3.0-or-later

# What it does: install what llamatron needs, asking nothing, then build it

# Install what llamatron needs and build it:
#
#     sh setup.sh
#
# It asks no question: whatever is missing is installed. First, on a Mac, it checks Apple's command line tools, and
# starts Apple's installer where they are missing, whose window asks for its own confirmation. It installs make, which
# the Makefile's everyday tasks need, jq, and Node.js, which builds the window's page, each through Homebrew on a Mac or
# on Linux where it is missing. Then it runs build.sh, which installs Rust where it is missing and builds llamatron.
# Last it installs the tools the commit check runs. FluidSynth, for General MIDI sound, is installed apart by
# user_scripts/install_fluidsynth.sh.

set -eu
# Run from the top folder, where this script is, wherever it is started from.
cd "$(dirname "$0")"

# Where Homebrew puts itself and what it installs on a Mac, Apple Silicon's first, for a shell whose PATH lacks them.
PATH="/opt/homebrew/bin:/usr/local/bin:$PATH"
export PATH

# Installs a program with Homebrew where its command is missing: the command, the program's name, Homebrew's name for it.
install_missing() {
    if command -v "$1" >/dev/null 2>&1; then
        echo "$2 is installed."
    elif command -v brew >/dev/null 2>&1; then
        echo "Installing $2 with Homebrew."
        brew install --yes "$3"
    else
        echo "$2 is not installed, nor Homebrew to install it with: install Homebrew from https://brew.sh, then run sh setup.sh again."
    fi
}

# Apple's command line tools come first on a Mac, since Homebrew needs them too.
sh development/scripts/check_apple_tools.sh --yes

# make runs the Makefile's everyday tasks.
install_missing make make make
# jq reads the JSON that the corpus download and the build pruner read.
install_missing jq jq jq
# Node.js, whose npm installs the packages of the window's page and builds it.
install_missing npm Node.js node

# The packages the window's page is built from, installed by npm from the page's lock file into
# src/ux/tauri/web/node_modules/.
if [ -d src/ux/tauri/web/node_modules ]; then
    echo "The window's page packages are installed."
elif command -v npm >/dev/null 2>&1; then
    echo "Installing the window's page packages with npm."
    npm --prefix src/ux/tauri/web ci
else
    echo "The window's page packages were not installed: npm, which comes with Node.js, installs them."
fi

sh build.sh --yes
# The tools the commit check runs, for working on llamatron rather than using it.
sh development/scripts/install_check_tools.sh --yes
