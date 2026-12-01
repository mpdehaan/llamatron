// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The notes each kind of doubling adds to a chord.

use llamatron_names::file_format;

/// What a value of a step's Double row plays again an octave away: the notes from a place to a place (None for the
/// end), lowest first, moved by so many octaves.
#[derive(Clone, Copy, Debug)]
pub struct DoubledNotes {
    pub name: &'static str,
    pub first: i64,
    pub last: Option<i64>,
    pub octaves: i64,
}

/// What a value of a step's Double row plays again, where the row has such a value.
pub fn doubled_notes(doubling: &str) -> Option<&'static DoubledNotes> {
    DOUBLED_NOTES
        .iter()
        .find(|doubled| doubled.name == doubling)
}

/// What each value of a step's Double row plays again an octave away.
pub static DOUBLED_NOTES: &[DoubledNotes] = &[
    DoubledNotes {
        name: file_format::Doubling::LOW_UP,
        first: 0,
        last: Some(1),
        octaves: 1,
    },
    DoubledNotes {
        name: file_format::Doubling::ALL_UP,
        first: 0,
        last: None,
        octaves: 1,
    },
    DoubledNotes {
        name: file_format::Doubling::ALL_DOWN,
        first: 0,
        last: None,
        octaves: -1,
    },
    DoubledNotes {
        name: file_format::Doubling::TOP_DOWN,
        first: -1,
        last: None,
        octaves: -1,
    },
];
