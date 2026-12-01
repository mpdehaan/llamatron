// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A scale's notes, spelled from its root.

use llamatron_model::values::note::Note;
use llamatron_model::values::scale::ScaleType;
use llamatron_strings::marks;

/// The octave a scale's notes are spelled in.
pub(crate) const SPELLING_OCTAVE: i64 = 4;

/// A scale's notes as one line, such as D E F G A B C, or nothing where its root or its kind is none there is.
pub fn scale_notes(root: &str, kind: &str) -> String {
    let Some(kind) = ScaleType::named(kind) else {
        return String::new();
    };
    let glide = false;
    let Ok(start) = Note::new(root, SPELLING_OCTAVE, None, None, glide) else {
        return String::new();
    };
    let mut names = Vec::new();
    for step in kind.get_shape() {
        let note = start.half_step(*step).ok();
        names.extend(note.map(|note| note.get_name()));
    }
    names.join(marks::MSG_SCALE_NOTES_GAP)
}
