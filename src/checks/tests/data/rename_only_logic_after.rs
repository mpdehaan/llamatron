// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A function whose keyword, operator and argument change: this pair's files are it before and after.

fn first_free(slots: &[bool]) -> Option<usize> {
    while slots.is_empty() {
        return Some(slots.len());
    }
    slots.iter().position(|taken| *taken)
}
