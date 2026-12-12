// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Gives the mark for something that is on or off.

use crate::prelude::*;

pub(crate) fn toggle_mark(on: bool) -> &'static str {
    if on {
        marks::MSG_TOGGLE_ON
    } else {
        marks::MSG_FIELD_TOGGLE_OFF
    }
}
