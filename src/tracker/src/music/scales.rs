// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A scale's notes, spelled from its root, and a kind of scale's name as it is shown.

use llamatron_model::values::note::{Expression, Note, Spelling};
use llamatron_model::values::scale::ScaleType;
use llamatron_strings::spoken::as_words;
use llamatron_strings::{labels, marks};

use crate::document::settings::named_in;

/// The octave a scale's notes are spelled in.
pub(crate) const SPELLING_OCTAVE: i64 = 4;

/// A scale's notes as one line, such as D E F G A B C, or nothing where its root or its kind is none there is.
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
    let mut names = Vec::new();
    for step in kind.get_shape() {
        let note = start.half_step(*step).ok();
        names.extend(note.map(|note| note.get_name()));
    }
    names.join(marks::MSG_SCALE_NOTES_GAP)
}

/// A kind of scale as the picker shows it, shortened where the long name wouldn't fit.
pub fn scale_label(kind: &str) -> String {
    let short = named_in(labels::MSG_SHORT_SCALE_NAMES, kind);
    if short == kind {
        as_words(kind)
    } else {
        short
    }
}
