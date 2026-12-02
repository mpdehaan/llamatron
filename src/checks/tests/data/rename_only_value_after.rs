// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A function whose number and text change: this pair's files are it before and after.

fn greeting(count: i64) -> String {
    format!("{} beats", count * 3)
}
