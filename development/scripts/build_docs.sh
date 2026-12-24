#!/bin/sh
# llamatron: a music program
# Copyright (C) 2026  Michael DeHaan
# SPDX-License-Identifier: GPL-3.0-or-later

# What it does: build the documentation website from docs/GUIDE.md and docs/ into output/web_docs/, with VitePress, installing what it needs

# The site is VitePress (https://vitepress.dev), which needs Node.js 18 or later. On a Mac it uses the
# Homebrew that matches the machine, /opt/homebrew on Apple Silicon and /usr/local on Intel, and when its
# Node.js is missing or too old it offers to install it with Homebrew, installing nothing without a yes.
# Then, in .cache/docs_site/ (ignored by git), it installs VitePress and its plugins at the versions
# development/scripts/docs_site/package.json and package-lock.json pin, only when one is missing or at another version, stages the pages
# with the screenshots development/scripts/make_screenshots.sh makes from a fresh record of the window,
# and builds the site into output/web_docs/, replacing what was there; the VitePress config builds the sidebar from the
# guide's tables (development/scripts/docs_site/vitepress_config/sidebar.mjs). Last it writes the commit it built from
# into output/web_docs/built_from_commit. make site builds the helper that the screenshots need before it runs this.
#
#     development/scripts/build_docs.sh
#     development/scripts/build_docs.sh preview     # build, then serve output/web_docs/ at http://localhost:4173/llamatron/

set -eu
cd "$(dirname "$0")/../.."

SOURCES='development/scripts/docs_site'
SITE='.cache/docs_site'
STAGING="$SITE/site"
OUT="$(pwd)/output/web_docs"
NEEDED_NODE=18

if [ "$(sysctl -n hw.optional.arm64 2>/dev/null || echo 0)" = '1' ]; then
    BREW_PREFIX='/opt/homebrew'
else
    BREW_PREFIX='/usr/local'
fi
PATH="$BREW_PREFIX/bin:$PATH"
export PATH

# Asks a yes or no question, and answers no when nobody is at the keyboard to say.
asked_yes() {
    answer=''
    if [ -t 0 ]; then
        printf '%s [y/N] ' "$1"
        read -r answer || answer=''
    fi
    [ "$answer" = 'y' ] || [ "$answer" = 'Y' ]
}

node_major() {
    "$BREW_PREFIX/bin/node" -v 2>/dev/null | sed 's/^v\([0-9]*\).*/\1/'
}

if [ ! -x "$BREW_PREFIX/bin/node" ] || [ "$(node_major)" -lt "$NEEDED_NODE" ]; then
    if [ ! -x "$BREW_PREFIX/bin/brew" ]; then
        echo "Node.js $NEEDED_NODE or later is needed, and Homebrew isn't in $BREW_PREFIX to install it: see https://brew.sh" >&2
        exit 1
    fi
    if asked_yes "Node.js $NEEDED_NODE or later is needed to build the site. Install it with Homebrew now?"; then
        "$BREW_PREFIX/bin/brew" install node
    else
        echo "Nothing was built. Install Node.js $NEEDED_NODE or later, then run this again." >&2
        exit 1
    fi
fi

mkdir -p "$SITE"
cp "$SOURCES/package.json" "$SITE/package.json"
if [ -f "$SOURCES/package-lock.json" ]; then
    cp "$SOURCES/package-lock.json" "$SITE/package-lock.json"
fi
# npm installs only when a module package.json pins is missing from node_modules or at another version, which npm ls
# reports by failing, never on every build.
if ! (cd "$SITE" && npm ls --depth=0 >/dev/null 2>&1); then
    echo "Installing VitePress into $SITE/node_modules"
    (cd "$SITE" && npm install --no-audit --no-fund --no-update-notifier --loglevel=error)
    cp "$SITE/package-lock.json" "$SOURCES/package-lock.json"
fi

# The staging folder, built afresh: the guide as the front page, index.md, every chapter in the subfolders docs/ has
# it in, the architecture page, and the screenshots. A link to the guide becomes one to the front page, and the links
# between the guide and the architecture page, a folder apart in the repository, become links beside each other.
# The Markdown in docs/ is never changed.
rm -rf "$STAGING"
mkdir -p "$STAGING/.vitepress"
to_front_page() {
    sed 's#\(](\(\.\./\)*\)GUIDE\.md#\1index.md#g'
}
sed 's#\.\./development/developer_docs/##g' docs/GUIDE.md | to_front_page > "$STAGING/index.md"
(cd docs && find . -name '*.md' ! -path ./GUIDE.md) | while read -r chapter; do
    mkdir -p "$STAGING/$(dirname "$chapter")"
    to_front_page < "docs/$chapter" > "$STAGING/$chapter"
done
sed 's#\.\./\.\./docs/##g' development/developer_docs/ARCHITECTURE.md | to_front_page > "$STAGING/ARCHITECTURE.md"
sh development/scripts/make_screenshots.sh
cp -R docs/screenshots "$STAGING/screenshots"
# The public folder's copy gives each screenshot a fixed address, screenshots/NAME.png at the site's top, which
# README.md shows on GitHub (2691 A); the pages' own pictures are copied into the site under names VitePress makes.
mkdir -p "$STAGING/public"
cp -R docs/screenshots "$STAGING/public/screenshots"
cp "$SOURCES/vitepress_config/config.mts" "$STAGING/.vitepress/config.mts"
cp "$SOURCES/vitepress_config/sidebar.mjs" "$STAGING/.vitepress/sidebar.mjs"

echo "Building the site into output/web_docs/"
(cd "$SITE" && LLAMATRON_SITE_OUT="$OUT" npx vitepress build site)
# GitHub Pages runs a site through Jekyll unless it holds .nojekyll, and Jekyll leaves out files starting with an underscore.
touch "$OUT/.nojekyll"
# The commit the site was built from, which development/scripts/check_site_commit.sh compares with the commit that is
# published.
git rev-parse HEAD > "$OUT/built_from_commit"

if [ "${1:-}" = 'preview' ]; then
    (cd "$SITE" && LLAMATRON_SITE_OUT="$OUT" npx vitepress preview site)
fi
