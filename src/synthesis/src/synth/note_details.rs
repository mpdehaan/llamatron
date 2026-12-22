// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What a note carries to a built-in synth beside its pitch and its velocity: the line of Words it says, and its marks,
//! whether it is accented and whether it glides. No MIDI message carries any of it.

use crate::synth::oscillators::speech::SaidLine;

/// A note's marks: whether its step, its hit or a generator accents it, and whether its step glides, whatever its
/// synth's own Glide.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct NoteMarks {
    pub accent: bool,
    pub glide: bool,
}

impl NoteMarks {
    /// These marks with another's added.
    pub fn with(self, added: NoteMarks) -> NoteMarks {
        NoteMarks { accent: self.accent || added.accent, glide: self.glide || added.glide }
    }
}

/// What a note carries to a built-in synth: the line of Words a pass of a pattern starts, on the note that says it,
/// which only a speech synth hears, and the note's marks. Ordered by its line first, so that at one moment a note that
/// steers a speech synth comes before the note that says a line, whatever their marks.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct NoteDetails {
    pub words_line: Option<SaidLine>,
    pub marks: NoteMarks,
}

impl From<NoteMarks> for NoteDetails {
    /// What a note that says no line carries.
    fn from(marks: NoteMarks) -> NoteDetails {
        NoteDetails { marks, ..NoteDetails::default() }
    }
}
