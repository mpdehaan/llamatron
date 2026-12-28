#!/bin/sh
# llamatron: a music program
# Copyright (C) 2026  Michael DeHaan
# SPDX-License-Identifier: GPL-3.0-or-later

# What it does: check that a Mac's Apple command line tools can build llamatron, offering to install them where missing
#
#     sh development/scripts/check_apple_tools.sh          # asks before starting Apple's installer
#     sh development/scripts/check_apple_tools.sh --yes    # the yes given at once, as setup.sh gives it
#
# setup.sh and make build run it before anything that needs the tools. It succeeds where they are complete, and on any
# system but a Mac. Where they are missing it offers to start Apple's installer. Where they are installed without the
# frameworks llamatron links, as an old copy can be after macOS is updated, it says how to replace them, since Apple's
# installer does nothing while a copy is there. It fails in both cases, so that the script that ran it stops.

set -eu
cd "$(dirname "$0")/../.."
. development/scripts/asked_yes.sh
read_yes_flag "$@"

COMMAND_LINE_TOOLS='/Library/Developer/CommandLineTools'
# Two of the frameworks llamatron links: one for its sound, one for its window.
NEEDED_FRAMEWORKS='CoreAudio WebKit'

has_needed_frameworks() {
    sdk="$(xcrun --show-sdk-path 2>/dev/null)" || return 1
    for framework in $NEEDED_FRAMEWORKS; do
        [ -d "$sdk/System/Library/Frameworks/$framework.framework" ] || return 1
    done
}

if [ "$(uname -s)" != 'Darwin' ]; then
    exit 0
fi

if ! tools="$(xcode-select -p 2>/dev/null)"; then
    echo "Building needs Apple's command line tools (a compiler and linker), which aren't installed."
    if asked_yes "Install them now, with xcode-select --install?"; then
        xcode-select --install || true
        echo "A window from Apple asks you to confirm. When its installer has finished, run the same command again."
    else
        echo "Nothing was installed, and nothing was built."
    fi
    exit 1
fi

if ! has_needed_frameworks; then
    echo "Apple's developer tools in $tools are out of date or incomplete: they lack the frameworks llamatron needs."
    if [ "$tools" = "$COMMAND_LINE_TOOLS" ]; then
        echo "Apple's installer replaces them only once they are removed. Remove them, which asks for your password, with:"
        echo "    sudo rm -rf $COMMAND_LINE_TOOLS"
        echo "then run the same command again to install the current ones."
    else
        echo "Update Xcode, then run the same command again."
    fi
    exit 1
fi
