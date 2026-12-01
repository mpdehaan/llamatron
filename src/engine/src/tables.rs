// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The file format's tables whose values the generated constants cannot hold, written by hand.

use llamatron_math::Rational;
use llamatron_names::file_format;

/// What a dotted and a triplet gate are multiplied by, as numerator and denominator: half as long again, and two
/// thirds.
const DOTTED: (i128, i128) = (3, 2);
const TRIPLET: (i128, i128) = (2, 3);

/// Each fixed chord symbol with the half steps its notes stand above the root.
pub static FIXED_CHORDS: &[(&str, &[i64])] = &[
    (file_format::ChordSymbol::MAJOR, &[4, 7]),
    (file_format::ChordSymbol::MINOR, &[3, 7]),
    (file_format::ChordSymbol::SUS2, &[2, 7]),
    (file_format::ChordSymbol::SUS4, &[5, 7]),
    (file_format::ChordSymbol::DIMINISHED, &[3, 6]),
    (file_format::ChordSymbol::AUGMENTED, &[4, 8]),
    (file_format::ChordSymbol::POWER, &[7]),
    (file_format::ChordSymbol::MAJOR6, &[4, 7, 9]),
    (file_format::ChordSymbol::MINOR6, &[3, 7, 9]),
    (file_format::ChordSymbol::DOMINANT7, &[4, 7, 10]),
    (file_format::ChordSymbol::MAJOR7, &[4, 7, 11]),
    (file_format::ChordSymbol::MINOR7, &[3, 7, 10]),
    (file_format::ChordSymbol::MINOR_MAJOR7, &[3, 7, 11]),
    (file_format::ChordSymbol::DIMINISHED7, &[3, 6, 9]),
    (file_format::ChordSymbol::HALF_DIMINISHED7, &[3, 6, 10]),
    (file_format::ChordSymbol::AUGMENTED7, &[4, 8, 10]),
    (file_format::ChordSymbol::AUGMENTED_MAJOR7, &[4, 8, 11]),
    (file_format::ChordSymbol::DOMINANT7_SUS4, &[5, 7, 10]),
    (file_format::ChordSymbol::ADD9, &[4, 7, 14]),
    (file_format::ChordSymbol::MINOR_ADD9, &[3, 7, 14]),
    (file_format::ChordSymbol::DOMINANT9, &[4, 7, 10, 14]),
    (file_format::ChordSymbol::MAJOR9, &[4, 7, 11, 14]),
    (file_format::ChordSymbol::MINOR9, &[3, 7, 10, 14]),
    (file_format::ChordSymbol::DOMINANT11, &[4, 7, 10, 14, 17]),
    (file_format::ChordSymbol::MAJOR11, &[4, 7, 11, 14, 17]),
    (file_format::ChordSymbol::MINOR11, &[3, 7, 10, 14, 17]),
    (
        file_format::ChordSymbol::DOMINANT13,
        &[4, 7, 10, 14, 17, 21],
    ),
    (file_format::ChordSymbol::MAJOR13, &[4, 7, 11, 14, 17, 21]),
    (file_format::ChordSymbol::MINOR13, &[3, 7, 10, 14, 17, 21]),
    (file_format::ChordSymbol::OCTAVE, &[12]),
    (file_format::ChordSymbol::MINOR_THIRD, &[3]),
    (file_format::ChordSymbol::MAJOR_THIRD, &[4]),
    (file_format::ChordSymbol::FOURTH, &[5]),
    (file_format::ChordSymbol::MINOR_SIXTH, &[8]),
    (file_format::ChordSymbol::MAJOR_SIXTH, &[9]),
];

/// What a step's Dot row makes of its gate: dotted or a triplet.
#[derive(Clone, Copy, Debug)]
pub enum GateDot {
    Dotted,
    Triplet,
}

impl GateDot {
    /// The Dot a Dot row's symbol names, or None for a symbol that is none of a Dot row's.
    pub fn named(symbol: &str) -> Option<GateDot> {
        match symbol {
            file_format::GateModifier::DOTTED => Some(GateDot::Dotted),
            file_format::GateModifier::TRIPLET => Some(GateDot::Triplet),
            _ => None,
        }
    }

    /// What the Dot multiplies a step's gate by.
    pub fn multiplier(self) -> Rational {
        match self {
            GateDot::Dotted => Rational::new(DOTTED.0, DOTTED.1),
            GateDot::Triplet => Rational::new(TRIPLET.0, TRIPLET.1),
        }
    }
}

/// What a step's gate is multiplied by when its Dot row makes it dotted or a triplet.
pub fn gate_modifier(symbol: &str) -> Option<Rational> {
    GateDot::named(symbol).map(GateDot::multiplier)
}

/// The notes a Double row plays again: a slice of the notes by pitch, from first, counted back from the top where it is
/// below zero, to last, None for to the end; and the octaves away it plays them.
#[derive(Clone, Copy, Debug)]
pub struct DoubledNotes {
    pub first: isize,
    pub last: Option<isize>,
    pub octaves: i64,
}

/// The notes a Double row's symbol plays again, or None for a symbol that is none of a Double row's.
pub fn doubled_notes(symbol: &str) -> Option<DoubledNotes> {
    let (first, last, octaves) = match symbol {
        file_format::Doubling::LOW_UP => (0, Some(1), 1),
        file_format::Doubling::ALL_UP => (0, None, 1),
        file_format::Doubling::ALL_DOWN => (0, None, -1),
        file_format::Doubling::TOP_DOWN => (-1, None, -1),
        _ => return None,
    };
    Some(DoubledNotes {
        first,
        last,
        octaves,
    })
}

pub fn fixed_chord(symbol: &str) -> Option<&'static [i64]> {
    FIXED_CHORDS
        .iter()
        .find(|(found, _)| *found == symbol)
        .map(|(_, shape)| *shape)
}
