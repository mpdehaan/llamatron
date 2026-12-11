// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Tauri's own build step: reads `tauri.conf.json` and the capabilities, and readies the built page for embedding.

fn main() {
    tauri_build::build();
}
