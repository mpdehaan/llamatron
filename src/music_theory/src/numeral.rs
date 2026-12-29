// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Roman numerals of a key's degrees, and how far each degree is above the first in the major and the minor scale.

/// The upper-case Roman numerals of the scale's degrees, the first degree's first.
pub const ROMAN_NUMERALS: [&str; 7] = ["I", "II", "III", "IV", "V", "VI", "VII"];
const MAJOR_HALF_STEPS: [i64; 7] = [0, 2, 4, 5, 7, 9, 11];
const MINOR_HALF_STEPS: [i64; 7] = [0, 2, 3, 5, 7, 8, 10];

/// The scale a key is in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeyScale {
    Major,
    Minor,
}

impl KeyScale {
    /// How many half steps each degree of this scale, 1 to 7, is above the key's first degree.
    pub fn shape(self) -> &'static [i64] {
        match self {
            KeyScale::Major => &MAJOR_HALF_STEPS,
            KeyScale::Minor => &MINOR_HALF_STEPS,
        }
    }
}
