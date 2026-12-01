// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The notes each kind of doubling adds to a chord.

use llamatron_names::file_format;

/// What each value of a step's Double row plays again an octave away: the notes from a place to a place (None for the
/// end), lowest first, moved by so many octaves.
pub static DOUBLED_NOTES: &[(&str, i64, Option<i64>, i64)] = &[
    (file_format::Doubling::LOW_UP, 0, Some(1), 1),
    (file_format::Doubling::ALL_UP, 0, None, 1),
    (file_format::Doubling::ALL_DOWN, 0, None, -1),
    (file_format::Doubling::TOP_DOWN, -1, None, -1),
];
