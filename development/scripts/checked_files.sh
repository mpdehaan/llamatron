#!/bin/sh
# llamatron: a music program
# Copyright (C) 2026  Michael DeHaan
# SPDX-License-Identifier: GPL-3.0-or-later

# What it does: names the folders and files the commit check reads, once, for every script that asks: the code, the
# examples and the tools with the recorded answers, the crates' lines, and the makefiles and the build script the check
# runs or people build with. A script reads it from the top folder with a dot, and then has them in $checked_files:
#
#     . development/scripts/checked_files.sh

checked_files='src development examples .claude/core/CODE.md Makefile Makefile.dev build.sh'
