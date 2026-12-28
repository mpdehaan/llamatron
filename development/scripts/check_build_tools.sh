#!/bin/sh
# llamatron: a music program
# Copyright (C) 2026  Michael DeHaan
# SPDX-License-Identifier: GPL-3.0-or-later

# What it does: check that what building llamatron needs is installed, installing nothing but Apple's command line
# tools, on a yes
#
#     sh development/scripts/check_build_tools.sh
#
# make build runs it first. It checks Apple's command line tools on a Mac, ALSA's headers on Linux, Node.js, and Rust,
# with its support for Intel Macs on a Mac with Apple Silicon. It stops at the first thing that is missing, saying what
# installs it.

set -eu
# Run from the top folder, the one above this script's folder's, wherever it is started from.
cd "$(dirname "$0")/../.."

INTEL='x86_64-apple-darwin'
PATH="$HOME/.cargo/bin:$PATH"

# Stops the build, saying what it needs that sh setup.sh installs.
stop_for_setup() {
    echo "Building needs $1, which isn't installed. Run sh setup.sh, which installs what is missing and then builds." >&2
    exit 1
}

sh development/scripts/check_apple_tools.sh

if [ "$(uname -s)" = 'Linux' ] && ! pkg-config --exists alsa 2>/dev/null; then
    echo "Building needs the ALSA sound library's headers and pkg-config, which weren't found." >&2
    echo "Install them with your system's packages, such as: sudo apt install libasound2-dev pkg-config" >&2
    echo "(on Fedora: sudo dnf install alsa-lib-devel pkgconf), then run make build again." >&2
    exit 1
fi
command -v npm >/dev/null 2>&1 || stop_for_setup 'Node.js'
command -v cargo >/dev/null 2>&1 || stop_for_setup 'Rust'

if [ "$(uname -s)" = 'Darwin' ] && [ "$(sysctl -n hw.optional.arm64 2>/dev/null || echo 0)" = '1' ]; then
    # A Rust installed for Intel builds a program that runs slowly under Rosetta.
    if rustc -vV | grep -q 'host: x86_64'; then
        echo "Rust here builds Intel programs, which would run under Rosetta. Switch it to Apple Silicon with:" >&2
        echo "    rustup set default-host aarch64-apple-darwin && rustup toolchain install stable" >&2
        exit 1
    fi
    # The program that runs plugins is built for Intel too, for the plugins built for Intel alone.
    [ -d "$(rustc --print sysroot)/lib/rustlib/$INTEL" ] || stop_for_setup "Rust's support for Intel Macs"
fi
