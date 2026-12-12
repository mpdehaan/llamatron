// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The notes each kind of doubling adds to a chord.

use llamatron_model::file::constants::file_format;

/// What a value of a step's Double row plays again an octave away: the notes from a place to a place (None for the
/// end), lowest first, moved by so many octaves.
#[derive(Clone, Copy, Debug)]
pub(crate) struct DoubleChoice {
    pub(crate) name: &'static str,
    pub(crate) first: i64,
    pub(crate) last: Option<i64>,
    pub(crate) octaves: i64,
}

/// What a value of a step's Double row plays again, where the row has such a value.
pub(crate) fn doubled_notes(doubling: &str) -> Option<&'static DoubleChoice> {
    DOUBLED_NOTES.iter().find(|doubled| doubled.name == doubling)
}

/// What each value of a step's Double row plays again an octave away.
pub(crate) static DOUBLED_NOTES: &[DoubleChoice] = &[
    DoubleChoice { name: file_format::DoublingWords::LOW_UP, first: 0, last: Some(1), octaves: 1 },
    DoubleChoice { name: file_format::DoublingWords::ALL_UP, first: 0, last: None, octaves: 1 },
    DoubleChoice { name: file_format::DoublingWords::ALL_DOWN, first: 0, last: None, octaves: -1 },
    DoubleChoice { name: file_format::DoublingWords::TOP_DOWN, first: -1, last: None, octaves: -1 },
];
