#!/bin/sh
# llamatron: a music program
# Copyright (C) 2026  Michael DeHaan
# SPDX-License-Identifier: GPL-3.0-or-later

# What it does: serve the documentation website, built into output/web_docs/, building it first where it is not built or a document has changed since, on this computer and open it in the browser; Ctrl+C stops it
#
#     sh user_scripts/launch_docs.sh [--port N] [--no-browser]

set -eu
# Plain sh. Run from the top folder, the one above this script's, wherever it is started from.
cd "$(dirname "$0")/.."

PORT=4173
BROWSER='yes'
while [ "$#" -gt 0 ]; do
    case "$1" in
        --port) PORT=$2; shift 2 ;;
        --no-browser) BROWSER='no'; shift ;;
        *) echo "unknown option $1; the options are --port N and --no-browser" >&2; exit 2 ;;
    esac
done

# The site is built where it isn't yet, and again when any document is newer than it, so that what opens is current; the
# build is make site, which builds first the development helper that pictures the window, and offers to install
# Node.js, as it needs it.
SITE_PAGE='output/web_docs/index.html'
if [ ! -f "$SITE_PAGE" ] || [ -n "$(find docs development/developer_docs -newer "$SITE_PAGE" -print -quit)" ]; then
    make site
fi

# VitePress's own preview serves the built site as GitHub Pages does, under /llamatron/, from the folder the build
# installed it in; Node.js is Homebrew's, as the build found it.
PATH="/opt/homebrew/bin:/usr/local/bin:$PATH"
export PATH
ADDRESS="http://localhost:$PORT/llamatron/"
echo "serving the documentation at $ADDRESS, Ctrl+C stops it"
if [ "$BROWSER" = 'yes' ]; then
    # The browser opens once the server has had a moment to start listening.
    (sleep 2 && { open "$ADDRESS" 2>/dev/null || xdg-open "$ADDRESS" 2>/dev/null || true; }) &
fi
OUT="$(pwd)/output/web_docs"
cd .cache/docs_site
LLAMATRON_SITE_OUT="$OUT" exec npx vitepress preview site --port "$PORT"
