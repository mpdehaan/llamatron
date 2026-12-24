#!/bin/sh
# llamatron: a music program
# Copyright (C) 2026  Michael DeHaan
# SPDX-License-Identifier: GPL-3.0-or-later

# What it does: fails, saying why, unless the website in output/web_docs/ was built from the commit checked out
#
# development/scripts/build_docs.sh writes the commit it built from into output/web_docs/built_from_commit. A website
# built from another commit shows pages and pictures that the program no longer has, so
# development/scripts/publish_docs.sh runs this before it publishes. It reads only, and pushes nothing.
#
#     sh development/scripts/check_site_commit.sh

set -eu
cd "$(dirname "$0")/../.."

built=$(cat output/web_docs/built_from_commit 2>/dev/null || true)
if [ "$built" != "$(git rev-parse HEAD)" ]; then
    echo 'Publishing requires a website built from this commit' >&2
    exit 1
fi
