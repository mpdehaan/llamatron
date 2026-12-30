#!/bin/sh
# llamatron: a music program
# Copyright (C) 2026  Michael DeHaan
# SPDX-License-Identifier: GPL-3.0-or-later

# What it does: delete what the builds and the tools made and can make again, as development/made_paths.tsv lists it, in
# the main checkout and in the lane's worktree, and say what was deleted and what is left, each with its size. It never
# deletes a worktree, code, a folder that lasts or output/. It refuses while a build, a check or a merge runs, and says
# which. It needs nothing built or installed.

set -eu
# Run from the top folder, the one above this script's, wherever it is started from.
cd "$(dirname "$0")/../.."

MADE='development/made_paths.tsv'
LANE='scratch/worktrees/lane'
TAB="$(printf '\t')"

# Whether a program has the lock of a file.
is_locked() {
    if [ ! -e "$1" ]; then
        return 1
    elif command -v flock >/dev/null 2>&1; then
        ! flock -n "$1" true
    else
        ! lockf -k -s -t 0 "$1" true
    fi
}

# Refuses where a program has the lock of one of some files: what runs, then the files.
refuse_while() {
    running=$1
    shift
    for lock in "$@"; do
        if is_locked "$lock"; then
            echo "clean: $running runs ($lock); run make clean again when it has finished" >&2
            exit 1
        fi
    done
}

# The kilobytes that files and folders take together, and kilobytes as gigabytes.
kilobytes_of() {
    du -skc "$@" | tail -1 | cut -f 1
}
gigabytes() {
    awk -v kilobytes="$1" 'BEGIN { printf "%5.1f GB", kilobytes * 1024 / 1e9 }'
}

# A line of what was done with a path, its size in kilobytes first, then what it is.
say() {
    printf '%s  %s  %-40s %s\n' "$1" "$(gigabytes "$2")" "$3" "$4"
}

# Deletes a path of the list in a copy of the repository, where it is there, and says so.
delete_made() {
    if [ -e "$1" ]; then
        size=$(kilobytes_of "$1")
        rm -rf "$1"
        say 'deleted' "$size" "$1" "$2"
    fi
}

refuse_while 'a merge' scratch/landing.lock
refuse_while 'a check' scratch/check.lock "$LANE/scratch/check.lock"
refuse_while 'a build' src/target/*/.cargo*lock src/target/*/*/.cargo*lock \
    "$LANE"/src/target/*/.cargo*lock "$LANE"/src/target/*/*/.cargo*lock scratch/cargo/*/.cargo*lock scratch/cargo/*/*/.cargo*lock

grep -v '^#' "$MADE" | while IFS="$TAB" read -r _ path copies kind what; do
    case "$kind" in
        build | tool | temporary)
            delete_made "$path" "$what"
            if [ "$copies" = 'each' ]; then
                delete_made "$LANE/$path" "$what"
            fi
            ;;
        *)
            if [ -d "$path" ]; then
                say 'left   ' "$(kilobytes_of "$path")" "$path" "$what"
            fi
            ;;
    esac
done
for path in scratch/*; do
    if [ -e "$path" ] && ! cut -f 2 "$MADE" | grep -qxF "$path"; then
        say 'left   ' "$(kilobytes_of "$path")" "$path" "not in $MADE"
    fi
done
echo "$(gigabytes "$(kilobytes_of .)" | sed 's/^ *//') in all. make build makes the program again."
