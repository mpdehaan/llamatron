// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The clock's text: a time in minutes and seconds, such as 3:05, or the mark of no time.

use llamatron_model::fields::shown_numbers::clock_text;
use llamatron_strings::marks;

/// A time in seconds as the clock shows it, rounded half to even; the mark of no time for none.
pub fn clock(seconds: Option<f64>) -> String {
    match seconds {
        None => marks::MSG_NO_TIME.to_string(),
        Some(seconds) => clock_text(seconds.round_ties_even() as i64),
    }
}
