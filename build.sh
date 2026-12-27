#!/bin/sh
# llamatron: a music program
# Copyright (C) 2026  Michael DeHaan
# SPDX-License-Identifier: GPL-3.0-or-later

# What it does: build llamatron, offering to install what building needs first

# Build llamatron, which ./llamatron.sh runs:
#
#     sh build.sh          # asks before installing anything
#     sh build.sh --yes    # the yes given at once, as setup.sh gives it: installs what is missing
#
# It checks what building needs, Apple's command line tools on a Mac, ALSA's headers on Linux, and Rust, with its support
# for Intel Macs on a Mac with Apple Silicon, and offers to install what is missing, installing nothing unless you say
# yes; then it builds llamatron's window, its backend within it, into src/target/release/llamatron, and beside it
# llamatron-plugin-host, which runs each plugin in a process of its own, and on a Mac with Apple Silicon
# llamatron-plugin-host-intel, which runs those built for Intel, the full optimized build every time. Running it again
# rebuilds only what changed.

set -eu
cd "$(dirname "$0")"
. development/scripts/asked_yes.sh
read_yes_flag "$@"

RUSTUP_URL='https://sh.rustup.rs'
INTEL='x86_64-apple-darwin'

if [ -x "$HOME/.cargo/bin/cargo" ]; then
    PATH="$HOME/.cargo/bin:$PATH"
fi

sh development/scripts/check_apple_tools.sh "$@"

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
    # The program that runs plugins is built for Intel too, for the plugins built for Intel alone.
    if [ ! -d "$(rustc --print sysroot)/lib/rustlib/$INTEL" ]; then
        if ! command -v rustup >/dev/null 2>&1; then
            echo "Building needs Rust's support for Intel Macs, which only a Rust installed by rustup can add."
            echo "Install Rust from https://rustup.rs, then run this script again."
            exit 1
        fi
        echo "Building needs Rust's support for Intel Macs, to run plugins built for Intel. rustup puts it in your home"
        echo "folder (~/.rustup), and can remove it again with: rustup target remove $INTEL"
        if asked_yes "Install it now, with rustup?"; then
            rustup target add "$INTEL"
        else
            echo "Nothing was installed, and nothing was built."
            exit 1
        fi
    fi
fi
# The development tools are built with llamatron, so that nothing they read, measure or show comes from a build older
# than the code.
mkdir -p src/target/release
touch src/target/release/build_started
cargo build --release --manifest-path src/Cargo.toml -p llamatron-helper -p llamatron-checks
# The time that the last whole build started, which llamatron-helper check-stale-build compares with the code.
sh development/scripts/build_window.sh
mv src/target/release/build_started src/target/release/built_at
echo 'llamatron is built: ./llamatron.sh opens it.'
