// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Where the piano roll's cursor and pointer are, for every front end, as the model's note edits take them: the note
//! the cursor is on, and a note dragged to another step and pitch or stretched.

use llamatron_model::objects::pattern::note_edits::{DragShape, NoteDrag, NotePlace};
use llamatron_model::objects::pattern::notes::{NoteEnd, NoteMove};
use llamatron_model::objects::pattern::roll_notes::RollNote;
use llamatron_model::objects::pattern::Pattern;
use llamatron_model::pages::pattern_cursor::PatternCursor;

use crate::pattern_page::{PatternPage, PatternShown};

/// A note of the piano roll dragged by the pointer, by the step it starts on: by its body, so that it starts on another
/// step at another pitch, by its right edge, so that it ends elsewhere, or from an empty cell, which draws it from there
/// to its last step, the entry size long where it has none.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RollDrag {
    Move { start: usize, to: usize, pitch: i64 },
    Stretch { start: usize, end: NoteEnd },
    Draw { start: usize, pitch: i64, last: Option<usize> },
}

impl PatternPage<'_> {
    /// Where the piano roll's cursor is, on the pattern as it stands.
    pub fn note_place(&self) -> NotePlace {
        let step = self.cursor_step();
        let roll = self.roll();
        let rows = roll.rows(self.view.fixed_rows());
        let pitch = roll.cursor_pitch(self.view.pitch(), &rows);
        let drawn = roll.note_on(pitch, step).map(RollNote::first_step);
        let covering = drawn.or_else(|| roll.covering.get(&step).copied());
        let note_under_cursor = drawn.filter(|start| roll.pitch_of(*start) == Some(pitch));
        NotePlace {
            name: self.name.to_string(),
            step,
            note_under_cursor,
            covering,
            note: roll.drawn_note(roll.pattern, step, pitch),
        }
    }

    /// The cell that the steps of `[` and `]` are made on: on a note of the piano roll, whichever of its steps the
    /// cursor is on, the one it starts on; else the cursor's own.
    pub fn stepped_cell(&self) -> PatternCursor {
        let cursor = self.view.cursor();
        if self.shown() != PatternShown::PianoRoll {
            return cursor;
        }
        self.note_place().note_under_cursor.map_or(cursor, |step| {
            let pitch = self.roll().pitch_of(step);
            PatternCursor { step, pitch, ..cursor }
        })
    }
}

impl RollDrag {
    /// The drag as the model makes it of a pattern as it stood when the drag began, its pitch the roll's note; a move
    /// to another pitch than the cursor's, where the drag's step before left it, is a new pitch to be heard.
    pub fn to_note_drag(self, page: &PatternPage<'_>, before: &Pattern) -> NoteDrag {
        let roll = page.roll();
        let (shape, is_new_pitch) = match self {
            RollDrag::Move { start, to, pitch } => {
                let is_new_pitch = page.view.pitch().is_some_and(|last| last != pitch);
                let note = roll.moved_note(before, start, pitch);
                (DragShape::Move(NoteMove { start, to, note }), is_new_pitch)
            }
            RollDrag::Stretch { start, end } => (DragShape::Stretch { start, end }, false),
            RollDrag::Draw { start, pitch, last } => {
                let note = roll.drawn_note(before, start, pitch);
                (DragShape::Draw { note, start, last }, false)
            }
        };
        NoteDrag { name: page.name.to_string(), before: before.clone(), shape, is_new_pitch }
    }
}
