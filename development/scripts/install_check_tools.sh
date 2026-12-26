#!/bin/sh
# llamatron: a music program
# Copyright (C) 2026  Michael DeHaan
# SPDX-License-Identifier: GPL-3.0-or-later

# What it does: offer to install the tools the commit check and the landing run, each only on a yes
#
#     sh development/scripts/install_check_tools.sh          # asks before installing each tool
#     sh development/scripts/install_check_tools.sh --yes    # the yes given at once, for a batch run: installs every missing tool
#
# The commit check (development/scripts/check_before_commit.sh) checks every dependency's license with cargo-deny,
# finds unused dependencies with cargo-machete and runs the tests side by side with cargo-nextest, which cargo installs.
# It lints with clippy, checks the layout with rustfmt, and in a landing finds dead code with rust-analyzer: three parts
# of Rust itself that build.sh's small installation of Rust leaves out, which rustup adds. Each goes in your home
# folder, and this script asks before installing each. It also points git blame at .git-blame-ignore-revs, so that a
# commit that only changed the layout is passed over.

set -eu
cd "$(dirname "$0")/../.."
. development/scripts/asked_yes.sh
read_yes_flag "$@"

# The tools, by crate.
DENY='cargo-deny'
MACHETE='cargo-machete'
NEXTEST='cargo-nextest'

if [ -x "$HOME/.cargo/bin/cargo" ]; then
    PATH="$HOME/.cargo/bin:$PATH"
fi

git config blame.ignoreRevsFile .git-blame-ignore-revs

if ! command -v cargo >/dev/null 2>&1; then
    echo "The check's tools need Rust, which isn't installed: run sh build.sh first."
    exit 1
fi

for tool in "$DENY" "$MACHETE" "$NEXTEST"; do
    if command -v "$tool" >/dev/null 2>&1; then
        echo "$tool is installed."
    elif asked_yes "Install $tool with cargo?"; then
        cargo install --locked "$tool"
    else
        echo "$tool was not installed; the commit check needs it."
    fi
done

# The parts of Rust, by rustup's names for them.
if ! command -v rustup >/dev/null 2>&1; then
    echo "The check also needs clippy, rustfmt and rust-analyzer, which this script adds only to a Rust that rustup installed."
    exit 0
fi
installed=$(rustup component list --installed)
for part in clippy rustfmt rust-analyzer; do
    if echo "$installed" | grep -q "^$part"; then
        echo "$part is installed."
    elif asked_yes "Install $part, a part of Rust, with rustup?"; then
        rustup component add "$part"
    else
        echo "$part was not installed; the commit check needs it."
    fi
done
