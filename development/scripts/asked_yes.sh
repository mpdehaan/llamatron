#!/bin/sh
# llamatron: a music program
# Copyright (C) 2026  Michael DeHaan
# SPDX-License-Identifier: GPL-3.0-or-later

# What it does: asks a yes or no question before a script installs something, or takes the yes from the command line. A
# script reads it from the top folder with a dot, gives it its own arguments where it takes --yes, and then asks:
#
#     . development/scripts/asked_yes.sh
#     read_yes_flag "$@"
#     if asked_yes "Install it?"; then

# The flag that gives the yes on the command line, so that nothing is asked.
YES_FLAG='--yes'
answer_given='no'

# Reads the script's arguments, of which the yes flag is the only one there is.
read_yes_flag() {
    for argument in "$@"; do
        if [ "$argument" = "$YES_FLAG" ]; then
            answer_given='yes'
        else
            echo "unknown option $argument; the one option is $YES_FLAG" >&2
            exit 1
        fi
    done
}

# Asks a yes or no question, and answers no when nobody is at the keyboard to say, unless the yes was given at once.
asked_yes() {
    if [ "$answer_given" = 'yes' ]; then
        return 0
    fi
    answer=''
    if [ -t 0 ]; then
        printf '%s [y/N] ' "$1"
        read -r answer || answer=''
    fi
    [ "$answer" = 'y' ] || [ "$answer" = 'Y' ]
}
