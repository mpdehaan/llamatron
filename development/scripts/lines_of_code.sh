#!/bin/sh
# llamatron: a music program
# Copyright (C) 2026  Michael DeHaan
# SPDX-License-Identifier: GPL-3.0-or-later
# What it does: lists the lines of llamatron's code in one language, counted by tokei: the lines of code, of comments
# and blank. `lines_of_code.sh rust` has a row for each crate, and `lines_of_code.sh typescript` a row for each folder
# of the window's page, its .ts and .tsx files together, and one for the files beside those folders; the last row of
# each is all of them. tokei is offered for install where it is missing, and installed only on a yes.

cd "$(dirname "$0")/../.." || exit 1
PATH="$HOME/.cargo/bin:$PATH"

. development/scripts/asked_yes.sh

# Prints a row: its name, then its counts.
print_row() {
    printf '%-12s %8s %8s %8s %8s %8s\n' "$@"
}

# Prints the row of a name for the files and folders after it, its counts those of every language of $types.
print_count() {
    name=$1
    shift
    print_row "$name" $(tokei "$@" --types "$types" --compact | awk -v types="$types" '
        BEGIN { split(types, names, ","); for (at in names) counted[names[at]] = 1 }
        $1 in counted { files += $2; lines += $3; code += $4; comments += $5; blanks += $6 }
        END { print files + 0, lines + 0, code + 0, comments + 0, blanks + 0 }')
}

case "$1" in
    rust) types=Rust top=src heading=crate ;;
    typescript) types=TypeScript,TSX top=src/ux/tauri/web/src heading=folder ;;
    *)
        echo 'usage: development/scripts/lines_of_code.sh rust|typescript' >&2
        exit 2
        ;;
esac

if ! command -v tokei >/dev/null 2>&1; then
    if ! asked_yes 'tokei counts the lines and is not installed. Install it now with cargo install tokei?'; then
        echo 'Not installed; install it with: cargo install tokei'
        exit 1
    fi
    cargo install tokei || exit 1
fi

print_row "$heading" files lines code comments blanks
if [ "$1" = rust ]; then
    for manifest in "$top"/*/Cargo.toml; do
        folder=$(dirname "$manifest")
        print_count "$(basename "$folder")" "$folder"
    done
else
    for folder in "$top"/*/; do
        print_count "$(basename "$folder")" "$folder"
    done
    print_count '(top)' "$top"/*.ts "$top"/*.tsx
fi
print_count all "$top"
