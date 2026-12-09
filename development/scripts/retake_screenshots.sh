#!/bin/sh
# llamatron: a music program
# Copyright (C) 2026  Michael DeHaan
# SPDX-License-Identifier: GPL-3.0-or-later

# What it does: retake the documents' screenshots in docs/screenshots/ from llamatron itself, print the lines a person
# sees that changed in each changed shot, before and after, and commit the shots that changed. make -f Makefile.dev shots runs it,
# after building the comparer it uses, so that no shot is taken from an older build.

set -eu
cd "$(dirname "$0")/../.."

if [ -n "$(git status --porcelain -- docs/screenshots)" ]; then
    echo "not retaken: docs/screenshots has changes that are not committed; commit or discard them first" >&2
    exit 1
fi
comparer=src/target/release/llamatron-helper
before=output/screenshots_before
rm -rf "$before"
mkdir -p "$before"
cp docs/screenshots/*.svg "$before"/
"$comparer" generate-screenshots docs/screenshots
"$comparer" show-screenshot-changes "$before" docs/screenshots
rm -rf "$before"
if [ -n "$(git status --porcelain -- docs/screenshots)" ]; then
    git add docs/screenshots
    git commit -q -m "update screenshots"
    echo "committed the screenshots that changed"
fi
