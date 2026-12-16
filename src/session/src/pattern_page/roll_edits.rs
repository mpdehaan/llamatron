// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Where the piano roll's cursor and pointer are, for every front end, as the model's note edits take them: the note
//! the cursor is on, and a note dragged to another step and pitch or stretched.

use llamatron_core::data::Data;
use llamatron_document::Document;
use llamatron_model::objects::pattern::note_edits::{DragShape, NoteDrag, NotePlace};
use llamatron_model::objects::pattern::notes::{NoteMove, StepNote};
use llamatron_model::objects::pattern::roll::Roll;
use llamatron_model::objects::pattern::Pattern;

use crate::pattern_page::PatternPage;

/// A note of the piano roll dragged by the pointer, by the step it starts on: by its body, so that it starts on another
/// step at another pitch, or by its right edge, so that it ends on another step.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RollDrag {
    Move { start: usize, to: usize, pitch: i64 },
    Stretch { start: usize, last: usize },
}

impl PatternPage<'_> {
    /// Where the piano roll's cursor is, on the pattern as it stands.
    pub fn note_place(&self) -> NotePlace {
        let step = self.cursor_step();
        let roll = Roll::of(self.document.scope(), self.name);
        let rows = roll.rows();
        let pitch = roll.cursor_pitch(self.view.pitch(), &rows);
        let covering = roll.covering.get(&step).copied();
        let note_under_cursor = covering.filter(|start| roll.pitch_of(*start) == Some(pitch));
        NotePlace {
            name: self.name.to_string(),
            step,
            note_under_cursor,
            covering,
            note: step_note(&roll, pitch),
        }
    }
}

impl RollDrag {
    /// The drag as the model makes it of a pattern as it stood when the drag began, its pitch the roll's note.
    pub fn to_note_drag(self, document: &Document, name: &str, before: &Pattern) -> NoteDrag {
        let shape = match self {
            RollDrag::Move { start, to, pitch } => {
                let note = step_note(&Roll::of(document.scope(), name), pitch);
                DragShape::Move(NoteMove { start, to, note })
            }
            RollDrag::Stretch { start, last } => DragShape::Stretch { start, last },
        };
        NoteDrag { name: name.to_string(), before: before.clone(), shape }
    }
}

/// The note a step holds to sound a pitch of the roll.
fn step_note(roll: &Roll<'_>, pitch: i64) -> StepNote {
    let (degree, octave, accidental) = roll.note_at(pitch);
    StepNote { degree: Data::whole(degree), octave, accidental }
}
