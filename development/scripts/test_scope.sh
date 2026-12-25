#!/bin/sh
# llamatron: a music program
# Copyright (C) 2026  Michael DeHaan
# SPDX-License-Identifier: GPL-3.0-or-later

# What it does: prints the functional tests' choice of tests, as a filter of cargo-nextest, for the paths a change
# touched, read one a line from its input; prints nothing where no test can be affected.
#
#     printf '%s\n' src/session/src/document/lists.rs | development/scripts/test_scope.sh
#
# A changed crate's tests run, and those of every crate depending on it, by nextest's own rdeps(); the crate of a path
# is the one whose folder holds it, from cargo metadata. The tests crate, which uses every crate, runs by its folders:
# src/tests/folder_crates.txt names the crates each folder uses, and a folder runs where one of them changed or depends
# on a crate that did; a change to the tests crate's own files outside its folders runs it whole. A change to what
# every crate reads (the workspace's own files, the examples, the tests' sets) runs every test. The window's page walk
# and the walk of every part at its extremes against a speaker's limits are left to the integration tests. It refuses where a folder of src/tests/main.rs has no line in the table, or the
# table names a folder or crate that does not exist.

set -e
# Run from the top folder, the one above this script's folder's, wherever it is started from.
cd "$(dirname "$0")/../.."
tests_crate=llamatron-tests
table=src/tests/folder_crates.txt
# The walks only the integration tests run: the window's of every page's fields, pickers and arrows, the one of every
# part at its extremes, which plays hours of sound, and the one of every engine's every note.
integration_only='(test(/^window::tests::page_walk::/) | test(/^synths::speaker_limits::/) | test(/^synths::every_note::/))'
folders=$(sed -n 's/^mod \([a-z_]*\);$/\1/p' src/tests/main.rs)
metadata=$(cargo metadata --manifest-path src/Cargo.toml --no-deps --format-version 1)
top=$(pwd)
# Each crate's folder, from the top folder, and each workspace dependency as "dependency dependent".
crate_folders=$(printf '%s' "$metadata" | jq -r '.packages[] | "\(.name) \(.manifest_path | rtrimstr("/Cargo.toml"))"' \
    | sed "s# $top/# #")
edges=$(printf '%s' "$metadata" | jq -r '.packages[] | .name as $dependent | .dependencies[] | select(.path)
    | "\(.name) \($dependent)"')
crates=$(printf '%s\n' "$crate_folders" | cut -d' ' -f1)
rows=$(grep -v '^#' "$table")

# Whether a word is one of a list's.
has() {
    printf '%s\n' $1 | grep -qx "$2"
}

# The table, checked against the folders of the tests crate and the workspace's crates.
problems=$(
    for folder in $folders; do
        printf '%s\n' "$rows" | grep -q "^$folder " || echo "$table: the folder $folder has no line"
    done
    printf '%s\n' "$rows" | while read -r folder used; do
        has "$folders" "$folder" || echo "$table: $folder is no folder of src/tests/main.rs"
        for crate in $used; do
            has "$crates" "$crate" || echo "$table: $crate is no crate of the workspace"
        done
    done
)
if [ -n "$problems" ]; then
    printf '%s\n' "$problems" >&2
    exit 1
fi

# The crates changed, and the tests crate's folders changed; every test where a path every crate reads changed.
changed=''
tests_folders=''
while read -r path; do
    case "$path" in
        src/Cargo.*|src/*.toml|examples/*|src/tests/data/*)
            echo "all() - $integration_only"
            exit 0 ;;
    esac
    folder=${path#src/tests/}
    folder=${folder%%/*}
    if [ "$folder" != "$path" ] && has "$folders" "$folder"; then
        tests_folders="$tests_folders $folder"
        continue
    fi
    # The crate whose folder holds the path: the longest such folder, as the window's tauri crate stands in its own.
    crate=$(printf '%s\n' "$crate_folders" | while read -r name crate_folder; do
        if [ "${path#"$crate_folder"/}" != "$path" ]; then
            echo "${#crate_folder} $name"
        fi
    done | sort -rn | head -1 | cut -d' ' -f2)
    changed="$changed $crate"
done

# Every crate the change reaches: those changed and those depending on them, one step of the graph at a time.
reached=$(printf '%s\n' $changed | sort -u)
while :; do
    more=$(
        printf '%s\n' $reached
        printf '%s\n' "$edges" | while read -r dependency dependent; do
            if has "$reached" "$dependency"; then
                echo "$dependent"
            fi
        done
    )
    more=$(printf '%s\n' $more | sort -u)
    [ "$more" != "$reached" ] || break
    reached=$more
done
if has "$changed" "$tests_crate"; then
    tests_folders=$folders
fi
tests_folders="$tests_folders $(printf '%s\n' "$rows" | while read -r folder used; do
    for crate in $used; do
        if has "$reached" "$crate"; then
            echo "$folder"
            break
        fi
    done
done)"

# The filter: every changed crate and its dependents but the tests crate, and the tests crate's folders by name.
terms=$(for crate in $(printf '%s\n' $changed | sort -u); do
    [ "$crate" = "$tests_crate" ] || echo "rdeps(=$crate)"
done | paste -sd'|' -)
folder_terms=$(for folder in $(printf '%s\n' $tests_folders | sort -u); do
    echo "test(/^$folder::/)"
done | paste -sd'|' -)
filter=''
if [ -n "$terms" ]; then
    filter="(($terms) - package(=$tests_crate))"
fi
if [ -n "$folder_terms" ]; then
    filter="$filter${filter:+ | }(package(=$tests_crate) & ($folder_terms))"
fi
if [ -n "$filter" ]; then
    echo "($filter) - $integration_only"
fi
