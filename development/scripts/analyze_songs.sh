#!/bin/sh
# llamatron: a music program
# Copyright (C) 2026  Michael DeHaan
# SPDX-License-Identifier: GPL-3.0-or-later

# What it does: the song analyzer, built and run: every song of each named set measured section by section and part by
# part, or with no set named every subgenre's wizard songs for the first four seeds; --parts adds each section's parts.

set -eu
cd "$(dirname "$0")/../.."

cargo build --manifest-path src/Cargo.toml --release --quiet -p llamatron-song-analyzer
exec src/target/release/llamatron-song-analyzer "$@"
