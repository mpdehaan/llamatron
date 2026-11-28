// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The file format's tables whose values the generated constants cannot hold (the Python file_format.py's FIXED_CHORDS,
//! GATE_MODIFIERS and DOUBLED_NOTES), written by hand.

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

/// What a step's gate is multiplied by when its Dot row makes it dotted or a triplet.
pub fn gate_modifier(symbol: &str) -> Option<Rational> {
    match symbol {
        file_format::GateModifier::DOTTED => Some(Rational::new(DOTTED.0, DOTTED.1)),
        file_format::GateModifier::TRIPLET => Some(Rational::new(TRIPLET.0, TRIPLET.1)),
        _ => None,
    }
}

/// The notes a Double row plays again, as a slice of the notes by pitch from first to last (None for to the end), and the
/// octaves away it plays them.
pub fn doubled_notes(symbol: &str) -> Option<(isize, Option<isize>, i64)> {
    match symbol {
        file_format::Doubling::LOW_UP => Some((0, Some(1), 1)),
        file_format::Doubling::ALL_UP => Some((0, None, 1)),
        file_format::Doubling::ALL_DOWN => Some((0, None, -1)),
        file_format::Doubling::TOP_DOWN => Some((-1, None, -1)),
        _ => None,
    }
}

pub fn fixed_chord(symbol: &str) -> Option<&'static [i64]> {
    FIXED_CHORDS
        .iter()
        .find(|(found, _)| *found == symbol)
        .map(|(_, shape)| *shape)
}
