// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Chords and the chord types llamatron names: a chord is notes sounded together, equal to
//! another of the same pitches and lengths in any order; a chord type is a shape, its notes above the root in half steps.

use crate::values::note::Note;

/// A chord type by the name of the member it is, an alias such as a second name for one shape read as that member.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ChordType {
    name: &'static str,
    shape: &'static [i64],
}

impl ChordType {}

#[derive(Clone, Debug)]
pub struct Chord {
    notes: Vec<Note>,
}

impl Chord {
    fn sorted_pitches_and_lengths(&self) -> Vec<(i64, bool, llamatron_math::Rational)> {
        let mut ordered: Vec<(i64, bool, llamatron_math::Rational)> = self
            .notes
            .iter()
            .map(|note| {
                (
                    note.midi_number(),
                    note.length().is_none(),
                    note.length().map(|length| length.to_rational()).unwrap_or_default(),
                )
            })
            .collect();
        ordered.sort();
        ordered
    }
}

impl PartialEq for Chord {
    fn eq(&self, other: &Chord) -> bool {
        self.sorted_pitches_and_lengths() == other.sorted_pitches_and_lengths()
    }
}
