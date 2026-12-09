#!/bin/sh
# llamatron: a music program
# Copyright (C) 2026  Michael DeHaan
# SPDX-License-Identifier: GPL-3.0-or-later

# What it does: offer to install the tools the commit check runs besides Rust's own, each only on a yes
#
#     sh development/scripts/install_check_tools.sh          # asks before installing each tool
#     sh development/scripts/install_check_tools.sh --yes    # the yes given at once, for a batch run: installs every missing tool
#
# The commit check (development/scripts/check_before_commit.sh) checks every dependency's license with cargo-deny and finds
# unused dependencies with cargo-machete, and commit.sh removes builds unused for a day with cargo-sweep. Each goes in
# your home folder through cargo, and this script asks before installing each. It also points git blame at
# .git-blame-ignore-revs, so that a commit that only changed the layout is passed over.

set -eu
cd "$(dirname "$0")/../.."

# The tools, by crate.
DENY='cargo-deny'
MACHETE='cargo-machete'
SWEEP='cargo-sweep'

if [ -x "$HOME/.cargo/bin/cargo" ]; then
    PATH="$HOME/.cargo/bin:$PATH"
fi

# The flag that gives the yes on the command line, so that nothing is asked.
YES_FLAG='--yes'
answer_given='no'
for argument in "$@"; do
    if [ "$argument" = "$YES_FLAG" ]; then
        answer_given='yes'
    else
        echo "unknown option $argument; the one option is $YES_FLAG"
        exit 1
    fi
done

# Asks a yes or no question, and answers no when nobody is at the keyboard to say, unless the yes was given at once.
asked_yes() {
    if [ "$answer_given" = 'yes' ]; then
        return 0
    fi
    answer=''
    if [ -t 0 ]; then
        printf '%s [y/N] ' "$1"
        read -r answer || answer=''
    fi
    [ "$answer" = 'y' ] || [ "$answer" = 'Y' ]
}

git config blame.ignoreRevsFile .git-blame-ignore-revs

if ! command -v cargo >/dev/null 2>&1; then
    echo "The check's tools need Rust, which isn't installed: run sh build.sh first."
    exit 1
fi

for tool in "$DENY" "$MACHETE" "$SWEEP"; do
    if command -v "$tool" >/dev/null 2>&1; then
        echo "$tool is installed."
    elif asked_yes "Install $tool with cargo?"; then
        cargo install --locked "$tool"
    else
        echo "$tool was not installed; the commit check and commit.sh need it."
    fi
done
