// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The clock's text: a time in minutes and seconds, such as 3:05, or the mark of no time.

use llamatron_math::constants::units::SECONDS_A_MINUTE;
use llamatron_math::Rational;
use llamatron_strings::marks;

use crate::prelude::*;

/// A time in seconds as the clock shows it, rounded half to even; the mark of no time for none.
pub fn clock(seconds: Option<f64>) -> String {
    match seconds {
        None => marks::MSG_NO_TIME.to_string(),
        Some(seconds) => {
            let total = seconds.round_ties_even() as i64;
            named(
                marks::MSG_CLOCK,
                &[
                    (fill::MINUTES, (total / SECONDS_A_MINUTE).into()),
                    (fill::SECONDS, (total % SECONDS_A_MINUTE).into()),
                ],
            )
        }
    }
}

/// Rounds half to even.
pub fn clock_from_rational(seconds: Rational) -> String {
    let total = seconds.round();
    named(
        marks::MSG_CLOCK,
        &[
            (fill::MINUTES, ((total / SECONDS_A_MINUTE as i128) as i64).into()),
            (fill::SECONDS, ((total % SECONDS_A_MINUTE as i128) as i64).into()),
        ],
    )
}
