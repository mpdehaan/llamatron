#!/bin/sh
# llamatron: a music program
# Copyright (C) 2026  Michael DeHaan
# SPDX-License-Identifier: GPL-3.0-or-later

# What it does: install what llamatron needs, asking nothing, then build it

# Install what llamatron needs and build it:
#
#     sh setup.sh
#
# Run it once; after that, make build builds llamatron again. It asks no question: whatever is missing is installed.
# On a Mac it first checks Apple's command line tools, and starts Apple's installer where they are missing, whose window
# asks for its own confirmation. It installs make, which runs every other command, jq, and Node.js, which builds the
# window's page, through Homebrew. It installs Rust from the Rust project, with its support for Intel Macs on a Mac with
# Apple Silicon, and the tools the commit check runs. Last it runs make build. FluidSynth, for General MIDI sound, is
# installed apart, by make install-fluidsynth.

set -eu
# Run from the top folder, where this script is, wherever it is started from.
cd "$(dirname "$0")"

RUSTUP_URL='https://sh.rustup.rs'
INTEL='x86_64-apple-darwin'

# Where Homebrew puts itself and what it installs on a Mac, Apple Silicon's first, and where Rust's installer puts Rust,
# for a shell whose PATH lacks them.
PATH="$HOME/.cargo/bin:/opt/homebrew/bin:/usr/local/bin:$PATH"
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

# Whether this is a Mac with Apple Silicon, which runs the plugins built for Intel Macs through a program built for one.
runs_intel_plugins() {
    [ "$(uname -s)" = 'Darwin' ] && [ "$(sysctl -n hw.optional.arm64 2>/dev/null || echo 0)" = '1' ]
}

# Apple's command line tools come first on a Mac, since Homebrew needs them too.
sh development/scripts/check_apple_tools.sh --yes

# make builds llamatron, so nothing goes on without it.
install_missing make make make
if ! command -v make >/dev/null 2>&1; then
    echo "Or install make with your system's packages: sudo apt install make (on Fedora: sudo dnf install make)." >&2
    exit 1
fi
# jq reads the JSON that the corpus download and the build pruner read.
install_missing jq jq jq
# Node.js, whose npm installs the packages of the window's page and builds it.
install_missing npm Node.js node

if command -v cargo >/dev/null 2>&1; then
    echo "Rust is installed."
else
    # It goes in the home folder (~/.cargo and ~/.rustup), needs no password, and is removed with rustup self uninstall.
    echo "Installing Rust with rustup, the Rust project's installer, from $RUSTUP_URL."
    curl --proto '=https' --tlsv1.2 -sSf "$RUSTUP_URL" | sh -s -- -y --profile minimal
fi
if runs_intel_plugins && [ ! -d "$(rustc --print sysroot)/lib/rustlib/$INTEL" ]; then
    if ! command -v rustup >/dev/null 2>&1; then
        echo "llamatron needs Rust's support for Intel Macs, which only a Rust installed by rustup can add." >&2
        echo "Install Rust from https://rustup.rs, then run sh setup.sh again." >&2
        exit 1
    fi
    echo "Installing Rust's support for Intel Macs, to run plugins built for Intel."
    rustup target add "$INTEL"
fi

# The tools the commit check runs, for working on llamatron rather than using it.
sh development/scripts/install_check_tools.sh --yes

make build
