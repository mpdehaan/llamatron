#!/bin/sh
# llamatron: a music program
# Copyright (C) 2026  Michael DeHaan
# SPDX-License-Identifier: GPL-3.0-or-later

# What it does: install what llamatron needs, then build it

# Install what llamatron needs and build it:
#
#     sh setup.sh
#
# It runs build.sh, which offers to install Rust and builds llamatron. FluidSynth, for General MIDI sound, is installed apart by
# user_scripts/install_fluidsynth.sh. It offers make, which the Makefile's everyday tasks need, through Homebrew on a
# Mac or on Linux where make is missing. Last it offers the tools the commit check runs, each asked about on its own.

set -eu
# Run from the top folder, where this script is, wherever it is started from.
cd "$(dirname "$0")"

# Asks a yes or no question, and answers no when nobody is at the keyboard to say.
asked_yes() {
    answer=''
    if [ -t 0 ]; then
        printf '%s [y/N] ' "$1"
        read -r answer || answer=''
    fi
    [ "$answer" = 'y' ] || [ "$answer" = 'Y' ]
}

# make runs the Makefile's everyday tasks; it is installed with Homebrew only on a yes.
if command -v make >/dev/null 2>&1; then
    echo "make is installed."
elif ! command -v brew >/dev/null 2>&1; then
    echo "make is not installed, nor Homebrew to install it with: install Homebrew from https://brew.sh, then run sh setup.sh again."
elif asked_yes "Install make with Homebrew?"; then
    brew install make
else
    echo "make was not installed; the Makefile's tasks need it, and every script still runs on its own."
fi

# jq reads the JSON that the corpus download and the build pruner read; it is installed with Homebrew only on a yes.
if command -v jq >/dev/null 2>&1; then
    echo "jq is installed."
elif ! command -v brew >/dev/null 2>&1; then
    echo "jq is not installed, nor Homebrew to install it with: install Homebrew from https://brew.sh, then run sh setup.sh again."
elif asked_yes "Install jq with Homebrew?"; then
    brew install jq
else
    echo "jq was not installed; the corpus download and the build pruner after each commit need it."
fi

# The packages the window's page is built from, installed by npm from the page's lock file into
# src/ux/tauri/web/node_modules/, only on a yes.
if [ -d src/ux/tauri/web/node_modules ]; then
    echo "The window's page packages are installed."
elif ! command -v npm >/dev/null 2>&1; then
    echo "npm is not installed, so the window's page cannot be built: install Node.js, then run sh setup.sh again."
elif asked_yes "Install the window's page packages with npm, from the page's lock file?"; then
    npm --prefix src/ux/tauri/web ci
else
    echo "The window's page packages were not installed; the window cannot be built without them."
fi

sh build.sh
# The tools the commit check runs, for working on llamatron rather than using it, each installed only on a yes.
sh development/scripts/install_check_tools.sh
