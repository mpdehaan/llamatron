// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Constants kept by hand, in the layout a generator first wrote them in.


pub const TIME_SIGNATURE_TEXT: &str = "{beats}/{unit}";
pub const MIN_BEATS: i64 = 1;
pub const MAX_BEATS: i64 = 32;
pub static UNITS: &[i64] = &[1, 2, 4, 8, 16, 32];
pub const UNITS_LISTED: &str = "1, 2, 4, 8, 16, 32";
pub const COMPOUND_GROUP: i64 = 3;
pub const SMALLEST_COMPOUND: i64 = 6;
pub const WHOLE: i64 = 1;
