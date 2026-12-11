#!/bin/sh
# llamatron: a music program
# Copyright (C) 2026  Michael DeHaan
# SPDX-License-Identifier: GPL-3.0-or-later

# Opens llamatron's window on its sample pages, while the tracker is still the program people play:
#     ./new_llamatron.sh

set -e

# The program runs from the top folder of the project, where this script is.
cd "$(dirname "$0")"

if [ ! -x src/target/release/llamatron-window ]; then
    echo "llamatron's window is not built, so please build it first:"
    echo '    sh development/scripts/build_window.sh'
    exit 1
fi
exec src/target/release/llamatron-window "$@"
