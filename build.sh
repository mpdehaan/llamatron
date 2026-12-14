#!/bin/sh
# llamatron: a music program
# Copyright (C) 2026  Michael DeHaan
# SPDX-License-Identifier: GPL-3.0-or-later

# What it does: build llamatron, offering to install what building needs first

# Build llamatron, which ./llamatron.sh runs:
#
#     sh build.sh
#
# It checks what building needs, Apple's command line tools on a Mac, ALSA's headers on Linux, and Rust, and offers to
# install what is missing, installing nothing unless you say yes; then it builds llamatron, its backend within it, into
# src/target/release/llamatron, the full optimized build every time. Running it again rebuilds only what changed.

set -eu
cd "$(dirname "$0")"

RUSTUP_URL='https://sh.rustup.rs'

# Asks a yes or no question, and answers no when nobody is at the keyboard to say.
asked_yes() {
    answer=''
    if [ -t 0 ]; then
        printf '%s [y/N] ' "$1"
        read -r answer || answer=''
    fi
    [ "$answer" = 'y' ] || [ "$answer" = 'Y' ]
}

if [ -x "$HOME/.cargo/bin/cargo" ]; then
    PATH="$HOME/.cargo/bin:$PATH"
fi

if [ "$(uname -s)" = 'Darwin' ] && ! xcode-select -p >/dev/null 2>&1; then
    echo "Building needs Apple's command line tools (a compiler and linker), which aren't installed."
    if asked_yes "Install them now? A window from Apple asks you to confirm."; then
        xcode-select --install || true
        echo "When Apple's installer has finished, run this script again."
    else
        echo "Nothing was installed, and nothing was built."
    fi
    exit 1
fi

if [ "$(uname -s)" = 'Linux' ] && ! pkg-config --exists alsa 2>/dev/null; then
    echo "Building needs the ALSA sound library's headers and pkg-config, which weren't found."
    echo "Install them with your system's packages, such as: sudo apt install libasound2-dev pkg-config"
    echo "(on Fedora: sudo dnf install alsa-lib-devel pkgconf), then run this script again."
    exit 1
fi

if ! command -v cargo >/dev/null 2>&1; then
    echo "Building needs Rust, which isn't installed. rustup, the Rust project's installer, puts it in your home folder"
    echo "(~/.cargo and ~/.rustup), needs no password, and can remove it again with: rustup self uninstall"
    if asked_yes "Install Rust now, from $RUSTUP_URL?"; then
        curl --proto '=https' --tlsv1.2 -sSf "$RUSTUP_URL" | sh -s -- -y --profile minimal
        PATH="$HOME/.cargo/bin:$PATH"
    else
        echo "Nothing was installed, and nothing was built."
        exit 1
    fi
fi

# On an Apple Silicon Mac a Rust installed for Intel builds a program that runs slowly under Rosetta.
if [ "$(uname -s)" = 'Darwin' ] && [ "$(sysctl -n hw.optional.arm64 2>/dev/null || echo 0)" = '1' ]; then
    if rustc -vV | grep -q 'host: x86_64'; then
        echo "Rust here builds Intel programs, which would run under Rosetta. Switch it to Apple Silicon with:"
        echo "    rustup set default-host aarch64-apple-darwin && rustup toolchain install stable"
        exit 1
    fi
fi
# The development tools are built with llamatron, so that nothing they read, measure or show comes from a build older
# than the code (CLAUDE.md, CHK4).
mkdir -p src/target/release
touch src/target/release/build_started
cargo build --release --manifest-path src/Cargo.toml -p llamatron-tracker -p llamatron-helper -p llamatron-checks
# The time that the last whole build started, which llamatron-helper check-stale-build compares with the code.
# The window, the product, is built with it, so that what a person opens is never older than the code.
sh development/scripts/build_window.sh
mv src/target/release/build_started src/target/release/built_at
echo 'llamatron is built: ./new_llamatron.sh opens the window, ./llamatron.sh the text UI.'
