// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The mark of a thing on or off, `▣` or `□`, as a toggle and a list of choices to pick among show it.

use llamatron_strings::marks;

/// The mark of a thing on or off.
pub fn toggle_mark(on: bool) -> &'static str {
    if on {
        marks::MSG_TOGGLE_ON
    } else {
        marks::MSG_FIELD_TOGGLE_OFF
    }
}
