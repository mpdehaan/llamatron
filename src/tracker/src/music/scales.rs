// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Lists a scale's notes and gives a scale type's name as it appears on screen.

use llamatron_model::values::note::{Expression, Note, Spelling};
use llamatron_model::values::scale::ScaleType;
use llamatron_strings::spoken::as_words;
use llamatron_strings::{labels, marks};

use crate::document::settings::named_in;

pub(crate) const SPELLING_OCTAVE: i64 = 4;

pub fn scale_notes(root: &str, kind: &str) -> String {
    let Some(kind) = ScaleType::named(kind) else {
        return String::new();
    };
    let Ok(start) = Note::new(
        Spelling {
            name: root,
            octave: SPELLING_OCTAVE,
        },
        Expression::default(),
    ) else {
        return String::new();
    };
    let mut note_names = Vec::new();
    for step in kind.shape() {
        let note = start.half_step(*step).ok();
        note_names.extend(note.map(|note| note.name()));
    }
    note_names.join(marks::MSG_SCALE_NOTES_GAP)
}

pub fn scale_label(kind: &str) -> String {
    let short = named_in(labels::MSG_SHORT_SCALE_NAMES, kind);
    if short == kind {
        as_words(kind)
    } else {
        short
    }
}
