#!/bin/sh
# llamatron: a music program
# Copyright (C) 2026  Michael DeHaan
# SPDX-License-Identifier: GPL-3.0-or-later

# What it does: make docs/screenshots/, the pictures the user guide shows, afresh from the pictures of a record of the
# window, as the table development/scripts/docs_site/screenshots.txt names them (2641 A).
#
# Each line of the table names a picture of the record, under its pictures/ folder, and the screenshot it becomes;
# a line starting # and an empty line are skipped. The pictures are the real application page at each look the
# window's tours stop at, once a tour, so the screenshots show what a person sees. docs/screenshots/ is never committed to main
# (.gitignore): build_docs.sh copies it into the website, and the website alone, on the gh-pages branch, holds it.
#
#     sh development/scripts/make_screenshots.sh [RECORD]
#
# RECORD is a folder llamatron-helper record-window made. With none named, a record is made first into
# scratch/records/screenshots/, with the helper make -f Makefile.dev helper builds. The plan is printed first, and
# nothing is written if a picture the table names is missing from the record.

set -eu
# Run from the top folder, the one above this script's folder's, wherever it is started from.
cd "$(dirname "$0")/../.."

TABLE='development/scripts/docs_site/screenshots.txt'
SCREENSHOTS='docs/screenshots'
HELPER='src/target/release/llamatron-helper'
record="${1:-}"
if [ -z "$record" ]; then
    record='scratch/records/screenshots'
    if [ ! -x "$HELPER" ]; then
        echo "screenshots: $HELPER isn't built; run make -f Makefile.dev helper" >&2
        exit 1
    fi
    echo "recording the window into $record"
    "$HELPER" record-window "$record"
fi
if [ ! -d "$record/pictures" ]; then
    echo "screenshots: $record/pictures isn't a record's pictures" >&2
    exit 1
fi

missing=0
while read -r picture screenshot; do
    case "$picture" in '' | '#'*) continue ;; esac
    echo "$record/pictures/$picture -> $SCREENSHOTS/$screenshot"
    if [ ! -f "$record/pictures/$picture" ]; then
        echo "screenshots: missing from the record: $picture" >&2
        missing=1
    fi
done < "$TABLE"
if [ "$missing" -ne 0 ]; then
    exit 1
fi

rm -rf "$SCREENSHOTS"
mkdir -p "$SCREENSHOTS"
while read -r picture screenshot; do
    case "$picture" in '' | '#'*) continue ;; esac
    cp "$record/pictures/$picture" "$SCREENSHOTS/$screenshot"
done < "$TABLE"
echo "made $SCREENSHOTS/ from $record"
