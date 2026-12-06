// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A chord as a Roman numeral in a major key: a degree of the key's scale, and whether it is the key's own chord or
//! one borrowed from the minor key on the same root, as bVII, bVI, bIII and iv are (HARMONY, "Borrowed Chords").

use llamatron_names::file_format::ScaleKind;

/// The notes a triad stacks in thirds.
pub const TRIAD_NOTES: i64 = 3;

/// Where a chord's notes come from: the key's own scale, or the minor scale on the same root.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Diatonic,
    BorrowedFromMinor,
}

/// A chord as a degree of the key and the side its notes come from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Numeral {
    degree: i64,
    side: Side,
}

impl Numeral {
    /// The key's own chord on a degree, 1 to 7.
    pub const fn diatonic(degree: i64) -> Numeral {
        Numeral {
            degree,
            side: Side::Diatonic,
        }
    }

    /// The chord on a degree of the minor key on the same root, such as bVII on degree 7.
    pub const fn borrowed(degree: i64) -> Numeral {
        Numeral {
            degree,
            side: Side::BorrowedFromMinor,
        }
    }

    pub fn degree(self) -> i64 {
        self.degree
    }

    pub fn side(self) -> Side {
        self.side
    }

    /// Whether this is the home chord, I.
    pub fn is_home(self) -> bool {
        self == I
    }

    /// The scale a step's chord is borrowed from, as a pattern's chord scale names it, or None for the key's own.
    pub fn chord_scale(self) -> Option<&'static str> {
        match self.side {
            Side::Diatonic => None,
            Side::BorrowedFromMinor => Some(ScaleKind::MINOR),
        }
    }
}

pub const I: Numeral = Numeral::diatonic(1);
pub const III: Numeral = Numeral::diatonic(3);
pub const IV: Numeral = Numeral::diatonic(4);
pub const V: Numeral = Numeral::diatonic(5);
pub const VI: Numeral = Numeral::diatonic(6);
pub const MINOR_IV: Numeral = Numeral::borrowed(4);
pub const FLAT_VI: Numeral = Numeral::borrowed(6);
pub const FLAT_VII: Numeral = Numeral::borrowed(7);

/// Whether a loop of chords mixes chords borrowed from the minor key with the major key's iii, which fight: the
/// flat-side chords go with each other and with I, IV and V, never with the sharp side's iii.
pub fn mixes_sides(chords: &[Numeral]) -> bool {
    let has_borrowed = chords
        .iter()
        .any(|chord| chord.side == Side::BorrowedFromMinor);
    has_borrowed && chords.contains(&III)
}
