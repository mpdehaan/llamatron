#!/bin/sh
# llamatron: a music program
# Copyright (C) 2026  Michael DeHaan
# SPDX-License-Identifier: GPL-3.0-or-later

# Opens llamatron's window on the set named, else on a new set; --stress-table opens it on the speed harness's table:
#     ./llamatron.sh [SET | --stress-table]

set -e

# The program runs from the top folder of the project, where this script is.
cd "$(dirname "$0")"

if [ ! -x src/target/release/llamatron ]; then
    echo 'llamatron is not built, so please build it first:'
    echo '    make build     (sh setup.sh the first time, which installs what it needs)'
    exit 1
fi
exec src/target/release/llamatron "$@"
