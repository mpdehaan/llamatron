// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A chord as a Roman numeral in a key: a degree of the key's scale, and whether it is the key's own chord or
//! one borrowed from the minor key on the same root, as bVII, bVI, bIII and iv are (HARMONY, "Borrowed Chords").

use crate::constants::scales::ScaleTypeWords;

/// The notes a triad stacks in thirds.
pub const TRIAD_NOTES: i64 = 3;

/// Where a chord's notes come from: the key's own scale, or the minor scale on the same root.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScaleOrigin {
    Diatonic,
    BorrowedFromMinor,
}

/// A chord as a degree of the key and the side its notes come from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Numeral {
    degree: i64,
    side: ScaleOrigin,
}

impl Numeral {
    /// The key's own chord on a degree, 1 to 7.
    pub(crate) const fn diatonic(degree: i64) -> Numeral {
        Numeral { degree, side: ScaleOrigin::Diatonic }
    }

    /// The chord on a degree of the minor key on the same root, such as bVII on degree 7.
    pub(crate) const fn borrowed(degree: i64) -> Numeral {
        Numeral { degree, side: ScaleOrigin::BorrowedFromMinor }
    }

    pub fn degree(self) -> i64 {
        self.degree
    }

    pub fn side(self) -> ScaleOrigin {
        self.side
    }

    /// Whether this is the home chord, I.
    pub fn is_home(self) -> bool {
        self == I
    }

    /// The scale a step's chord is borrowed from, as a pattern's chord scale names it, or None for the key's own.
    pub fn chord_scale(self) -> Option<&'static str> {
        match self.side {
            ScaleOrigin::Diatonic => None,
            ScaleOrigin::BorrowedFromMinor => Some(ScaleTypeWords::MINOR),
        }
    }

    /// The degrees of the major key that the chord's root, third and fifth fall on, in that order, leaving out a
    /// borrowed tone the major key does not hold (bVII's root): the notes a tune may lean on over the chord.
    pub fn tones_in_key(self) -> Vec<i64> {
        let steps = match self.side {
            ScaleOrigin::Diatonic => &MAJOR_HALF_STEPS,
            ScaleOrigin::BorrowedFromMinor => &MINOR_HALF_STEPS,
        };
        CHORD_TONE_DEGREES
            .iter()
            .filter_map(|above| {
                let place = (self.degree - 1 + above).rem_euclid(DEGREES_IN_A_SCALE) as usize;
                let half_steps = steps[place];
                let in_major = MAJOR_HALF_STEPS.iter().position(|held| *held == half_steps)?;
                Some(in_major as i64 + 1)
            })
            .collect()
    }
}

/// The degrees of a scale, and the half steps above the root of each degree of the major and the minor scale.
pub const DEGREES_IN_A_SCALE: i64 = 7;
/// The upper-case Roman numerals of the scale's degrees, the first degree's first.
pub const ROMAN_NUMERALS: [&str; 7] = ["I", "II", "III", "IV", "V", "VI", "VII"];
const MAJOR_HALF_STEPS: [i64; 7] = [0, 2, 4, 5, 7, 9, 11];
const MINOR_HALF_STEPS: [i64; 7] = [0, 2, 3, 5, 7, 8, 10];
/// The degrees above a chord's root that its third and fifth stand on, stacked in thirds.
const CHORD_TONE_DEGREES: [i64; 3] = [0, 2, 4];

/// The scale a song's key is in: its chords are the scale's own on each degree, and its tune's steps are the
/// scale's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeyScale {
    Major,
    Minor,
}

impl KeyScale {
    /// The scale's kind as a set file writes it.
    pub fn kind(self) -> &'static str {
        match self {
            KeyScale::Major => ScaleTypeWords::MAJOR,
            KeyScale::Minor => ScaleTypeWords::MINOR,
        }
    }

    /// The half steps each degree of this scale, 1 to 7, stands above the key's first degree.
    pub fn shape(self) -> &'static [i64] {
        match self {
            KeyScale::Major => &MAJOR_HALF_STEPS,
            KeyScale::Minor => &MINOR_HALF_STEPS,
        }
    }
}

pub const I: Numeral = Numeral::diatonic(1);
pub const II: Numeral = Numeral::diatonic(2);
pub const III: Numeral = Numeral::diatonic(3);
pub const IV: Numeral = Numeral::diatonic(4);
pub const V: Numeral = Numeral::diatonic(5);
pub const VI: Numeral = Numeral::diatonic(6);
pub const VII: Numeral = Numeral::diatonic(7);
pub const FLAT_III: Numeral = Numeral::borrowed(3);
pub const MINOR_IV: Numeral = Numeral::borrowed(4);
pub const FLAT_VI: Numeral = Numeral::borrowed(6);
pub const FLAT_VII: Numeral = Numeral::borrowed(7);
