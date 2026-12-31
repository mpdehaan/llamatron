// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Where a pattern's cursor and pointer are on its notes, for every front end, as the model's edits take them: the note
//! the cursor is on, and a note dragged to another step and row or stretched.

use llamatron_model::commands::operation::{Operation, Target};
use llamatron_model::objects::pattern::hit_edits::{HitCell, HitDrag, MOVE_HIT};
use llamatron_model::objects::pattern::note_edits::{DragShape, NoteDrag, NotePlace, DRAG_NOTE};
use llamatron_model::objects::pattern::notes::{NoteEnd, NoteMove};
use llamatron_model::objects::pattern::roll_notes::RollNote;
use llamatron_model::objects::pattern::Pattern;
use llamatron_model::pages::pattern_cursor::PatternCursor;

use crate::pattern_page::{CursorGrid, PatternPage};

/// A note dragged by the pointer, by the step it starts on: by its body, so that it starts on another step on another
/// row, by its right edge, so that it ends elsewhere, or from an empty cell, which draws it from there to where it ends,
/// the entry size long where it has no end.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RollDrag {
    Move { start: usize, from_row: i64, to: usize, row: i64 },
    Stretch { start: usize, end: NoteEnd },
    Draw { start: usize, pitch: i64, end: Option<NoteEnd> },
}

impl PatternPage<'_> {
    /// Where the piano roll's cursor is, on the pattern as it stands.
    pub fn note_place(&self) -> NotePlace {
        let step = self.cursor_step();
        let roll = self.roll();
        let pitch = roll.cursor_pitch(self.view.pitch(), &roll.rows());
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
        if self.cursor_grid() != CursorGrid::Roll {
            return cursor;
        }
        self.note_place().note_under_cursor.map_or(cursor, |step| {
            let pitch = self.roll().pitch_of(step);
            PatternCursor { step, pitch, ..cursor }
        })
    }

    /// Whether the notes of the page's grid have lengths that a drag gives them.
    pub fn offers_lengths(&self) -> bool {
        !self.is_kit() && self.roll().plays_lengths()
    }

    /// What a drag does to the page's pattern, from the pattern as it was before it.
    pub fn drag(&self, drag: RollDrag, before: &Pattern) -> (&'static Operation, Target) {
        match drag {
            RollDrag::Move { start, from_row, to, row } if self.is_kit() => {
                let kit = self.kit_grid();
                let cell = |row: i64, step: usize| HitCell { sound: kit.drum(row).sound, step };
                let (from, to) = (cell(from_row, start), cell(row, to));
                let drag =
                    HitDrag { name: self.name.to_string(), before: before.clone(), from, to };
                (&MOVE_HIT, Target::HitDrag(Box::new(drag)))
            }
            _ => (&DRAG_NOTE, Target::NoteDrag(Box::new(self.note_drag(drag, before)))),
        }
    }

    /// A drag on the piano roll, its row the roll's note; a move to another pitch than the cursor's, where the drag's
    /// step before left it, is a new pitch to be heard.
    fn note_drag(&self, drag: RollDrag, before: &Pattern) -> NoteDrag {
        let roll = self.roll();
        let (shape, is_new_pitch) = match drag {
            RollDrag::Move { start, to, row, .. } => {
                let is_new_pitch = self.view.pitch().is_some_and(|last| last != row);
                let note = roll.moved_note(before, start, row);
                (DragShape::Move(NoteMove { start, to, note }), is_new_pitch)
            }
            RollDrag::Stretch { start, end } => (DragShape::Stretch { start, end }, false),
            RollDrag::Draw { start, pitch, end } => {
                let note = roll.drawn_note(before, start, pitch);
                (DragShape::Draw { note, start, end }, false)
            }
        };
        NoteDrag { name: self.name.to_string(), before: before.clone(), shape, is_new_pitch }
    }
}
