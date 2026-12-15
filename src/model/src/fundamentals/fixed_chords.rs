// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The fixed chord symbols a step's Chord row may hold, each with the half steps its notes stand above the root.

use llamatron_strings::utils::pairs::lookup;

use crate::file::constants::file_format;
use crate::fundamentals::tables::chord_shapes;

/// Each fixed chord symbol with the half steps its notes stand above the root.
pub static FIXED_CHORDS: &[(&str, &[i64])] = &[
    (file_format::ChordSymbol::MAJOR, chord_shapes::MAJOR),
    (file_format::ChordSymbol::MINOR, chord_shapes::MINOR),
    (file_format::ChordSymbol::SUS2, chord_shapes::SUS2),
    (file_format::ChordSymbol::SUS4, chord_shapes::SUS4),
    (file_format::ChordSymbol::DIMINISHED, chord_shapes::DIMINISHED),
    (file_format::ChordSymbol::AUGMENTED, chord_shapes::AUGMENTED),
    (file_format::ChordSymbol::POWER, chord_shapes::POWER),
    (file_format::ChordSymbol::MAJOR6, chord_shapes::MAJOR6),
    (file_format::ChordSymbol::MINOR6, chord_shapes::MINOR6),
    (file_format::ChordSymbol::DOMINANT7, chord_shapes::DOMINANT7),
    (file_format::ChordSymbol::MAJOR7, chord_shapes::MAJOR7),
    (file_format::ChordSymbol::MINOR7, chord_shapes::MINOR7),
    (file_format::ChordSymbol::MINOR_MAJOR7, chord_shapes::MINOR_MAJOR7),
    (file_format::ChordSymbol::DIMINISHED7, chord_shapes::DIMINISHED7),
    (file_format::ChordSymbol::HALF_DIMINISHED7, chord_shapes::HALF_DIMINISHED7),
    (file_format::ChordSymbol::AUGMENTED7, chord_shapes::AUGMENTED7),
    (file_format::ChordSymbol::AUGMENTED_MAJOR7, chord_shapes::AUGMENTED_MAJOR7),
    (file_format::ChordSymbol::DOMINANT7_SUS4, chord_shapes::DOMINANT7_SUS4),
    (file_format::ChordSymbol::ADD9, chord_shapes::ADD9),
    (file_format::ChordSymbol::MINOR_ADD9, chord_shapes::MINOR_ADD9),
    (file_format::ChordSymbol::DOMINANT9, chord_shapes::DOMINANT9),
    (file_format::ChordSymbol::MAJOR9, chord_shapes::MAJOR9),
    (file_format::ChordSymbol::MINOR9, chord_shapes::MINOR9),
    (file_format::ChordSymbol::DOMINANT11, chord_shapes::DOMINANT11),
    (file_format::ChordSymbol::MAJOR11, chord_shapes::MAJOR11),
    (file_format::ChordSymbol::MINOR11, chord_shapes::MINOR11),
    (file_format::ChordSymbol::DOMINANT13, chord_shapes::DOMINANT13),
    (file_format::ChordSymbol::MAJOR13, chord_shapes::MAJOR13),
    (file_format::ChordSymbol::MINOR13, chord_shapes::MINOR13),
    (file_format::ChordSymbol::OCTAVE, chord_shapes::OCTAVE),
    (file_format::ChordSymbol::MINOR_THIRD, chord_shapes::MINOR_THIRD),
    (file_format::ChordSymbol::MAJOR_THIRD, chord_shapes::MAJOR_THIRD),
    (file_format::ChordSymbol::FOURTH, chord_shapes::FOURTH),
    (file_format::ChordSymbol::MINOR_SIXTH, chord_shapes::MINOR_SIXTH),
    (file_format::ChordSymbol::MAJOR_SIXTH, chord_shapes::MAJOR_SIXTH),
];

pub fn fixed_chord(symbol: &str) -> Option<&'static [i64]> {
    lookup(FIXED_CHORDS, &symbol).copied()
}
