// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Whole numbers as a set file holds them, in the units every crate reckons with: a percentage as a share, and a time
//! in milliseconds, or in tenths of one, as seconds.

use llamatron_math::constants::units::{MILLISECONDS_A_SECOND, PERCENT};

/// How many tenths of a millisecond make a millisecond.
const TENTHS_A_MILLISECOND: i64 = 10;

/// A percentage as a share, from 0 to 1.
pub fn share(percent: i64) -> f64 {
    percent as f64 / PERCENT as f64
}

/// A time in milliseconds, in seconds.
pub fn seconds(milliseconds: i64) -> f64 {
    milliseconds as f64 / MILLISECONDS_A_SECOND as f64
}

/// A time in tenths of a millisecond, in seconds.
pub fn seconds_from_tenths(tenths: i64) -> f64 {
    tenths as f64 / (MILLISECONDS_A_SECOND * TENTHS_A_MILLISECOND) as f64
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Half, as a percentage and as a share; a quarter of a second in milliseconds, and a tenth in tenths of one.
    const HALF_PERCENT: i64 = 50;
    const HALF: f64 = 0.5;
    const QUARTER_SECOND_MILLISECONDS: i64 = 250;
    const QUARTER_SECOND: f64 = 0.25;
    const TENTH_SECOND_TENTHS: i64 = 1_000;
    const TENTH_SECOND: f64 = 0.1;

    #[test]
    fn a_percentage_is_a_share_and_a_time_is_in_seconds() {
        assert_eq!(share(HALF_PERCENT), HALF);
        assert_eq!(seconds(QUARTER_SECOND_MILLISECONDS), QUARTER_SECOND);
        assert_eq!(seconds_from_tenths(TENTH_SECOND_TENTHS), TENTH_SECOND);
    }
}
