// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The names of the Program EQ's own settings and of its frequency steps, as the set file and the spec write them.

/// The effect's name, as an effect block names it.
pub const NAME: &str = "program_eq";

pub const LOW_FREQ: &str = "eq_low_freq";
pub const LOW_BOOST: &str = "eq_low_boost";
pub const LOW_ATTEN: &str = "eq_low_atten";
pub const HIGH_FREQ: &str = "eq_high_freq";
pub const HIGH_BOOST: &str = "eq_high_boost";
pub const BANDWIDTH: &str = "eq_bandwidth";
pub const HIGH_ATTEN: &str = "eq_high_atten";
pub const SHELF: &str = "eq_shelf";

/// The frequency steps, each written as its hertz and unit, since a bare number would read back as a number.
pub const HZ_20: &str = "20hz";
pub const HZ_30: &str = "30hz";
pub const HZ_45: &str = "45hz";
pub const HZ_60: &str = "60hz";
pub const HZ_80: &str = "80hz";
pub const HZ_100: &str = "100hz";
pub const HZ_150: &str = "150hz";
pub const KHZ_2: &str = "2khz";
pub const KHZ_3: &str = "3khz";
pub const KHZ_4: &str = "4khz";
pub const KHZ_5: &str = "5khz";
pub const KHZ_6_5: &str = "6_5khz";
pub const KHZ_7_5: &str = "7_5khz";
pub const KHZ_8: &str = "8khz";
pub const KHZ_10: &str = "10khz";
pub const KHZ_12: &str = "12khz";
pub const KHZ_15: &str = "15khz";
pub const KHZ_16: &str = "16khz";
pub const KHZ_20: &str = "20khz";
