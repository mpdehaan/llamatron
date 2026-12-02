#!/bin/sh
# llamatron: a music program
# Copyright (C) 2026  Michael DeHaan
# SPDX-License-Identifier: GPL-3.0-or-later
# What it does: lists the lines of Rust in each of llamatron's crates, and in all of them, counted by tokei: the lines
# of code, of comments and blank. tokei is offered for install where it is missing, and installed only on a yes.

cd "$(dirname "$0")/../.." || exit 1
PATH="$HOME/.cargo/bin:$PATH"

# Asks a yes or no question, and answers no when nobody is at the keyboard to say.
asked_yes() {
    answer=''
    if [ -t 0 ]; then
        printf '%s [y/N] ' "$1"
        read -r answer || answer=''
    fi
    [ "$answer" = 'y' ] || [ "$answer" = 'Y' ]
}

if ! command -v tokei >/dev/null 2>&1; then
    if ! asked_yes 'tokei counts the lines and is not installed. Install it now with cargo install tokei?'; then
        echo 'Not installed; install it with: cargo install tokei'
        exit 1
    fi
    cargo install tokei || exit 1
fi

printf '%-12s %8s %8s %8s %8s %8s\n' crate files lines code comments blanks
for manifest in src/*/Cargo.toml; do
    crate=$(dirname "$manifest")
    tokei "$crate" --types Rust --compact | awk -v name="$(basename "$crate")" \
        '$1 == "Rust" { printf "%-12s %8s %8s %8s %8s %8s\n", name, $2, $3, $4, $5, $6 }'
done
tokei src --types Rust --compact | awk \
    '$1 == "Rust" { printf "%-12s %8s %8s %8s %8s %8s\n", "all", $2, $3, $4, $5, $6 }'
