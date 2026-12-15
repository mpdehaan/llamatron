// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What a key does on the piano roll, for every front end: the note the cursor is on, and each act on it, put or taken
//! away, lengthened or shortened by a step, split, made sharp or flat, or grabbed, each made as one change of the pattern
//! or refused in words.

use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::refused::Refused;
use llamatron_math::Rational;
use llamatron_model::file::constants::file_format::PatternRowWords;
use llamatron_model::objects::pattern::notes::{self, value, NoteMove, NoteSpan, StepNote};
use llamatron_model::objects::pattern::{Pattern, ENTRY_SIZE};
use llamatron_strings::errors;

use crate::document::Document;
use crate::pattern_page::roll::Roll;
use crate::pattern_page::PatternPage;

/// What a key does to the piano roll's note under the cursor: put one there or take it away, take it away, shorten or
/// lengthen it by a step, split it at the cursor, step it sharp or flat, or grab it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RollAct {
    Place,
    Erase,
    Shorter,
    Longer,
    Split,
    SharpOrFlat,
    Grab,
}

/// Where the piano roll's cursor is: its step, the start of the note it is on and of the note sounding on its step,
/// the note a note put there would be, the pattern's step size and entry size, and whether the note it is on is
/// grabbed.
pub struct RollTarget {
    pub step: usize,
    pub note_under_cursor: Option<usize>,
    pub covering: Option<usize>,
    pub note: StepNote,
    pub step_size: Rational,
    pub entry_size: Rational,
    pub grabs: bool,
}

impl PatternPage<'_> {
    /// Where the piano roll's cursor is, on the pattern as it stands.
    pub fn roll_target(&self) -> RollTarget {
        let step = self.cursor_step();
        let roll = Roll::of(self.document, self.name);
        let rows = roll.rows();
        let pitch = self.view.cursor_pitch(&roll, &rows);
        let covering = roll.covering.get(&step).copied();
        let note_under_cursor = covering.filter(|start| roll.pitch_of(*start) == Some(pitch));
        let (degree, octave, accidental) = roll.note_at(pitch);
        let entry_size = roll
            .pattern
            .own(&ENTRY_SIZE)
            .or_else(|| self.document.song().own(&ENTRY_SIZE))
            .unwrap_or(roll.step_size);
        let grabs = note_under_cursor.is_some_and(|start| {
            value(roll.pattern, PatternRowWords::GRAB, start).is_some_and(|grab| grab.is_true())
        });
        RollTarget {
            step,
            note_under_cursor,
            covering,
            note: StepNote { degree: Data::whole(degree), octave, accidental },
            step_size: roll.step_size,
            entry_size,
            grabs,
        }
    }
}

impl RollTarget {
    /// The start of the note the cursor is on; refused where it is on none.
    fn note_start(&self) -> Result<usize, Refused> {
        self.note_under_cursor.ok_or_else(|| Refused::said(errors::ERR_NO_NOTE_HERE.to_string()))
    }

    /// A note of the entry size put on the cursor's step.
    fn drawn(&self, pattern: &mut Pattern) -> Result<(), Refused> {
        let span = NoteSpan { step: self.step, length: self.entry_size, step_size: self.step_size };
        notes::draw_note(pattern, self.note.clone(), &span)
    }
}

/// A note of the piano roll dragged by the pointer, by the step it starts on: by its body, so that it starts on another
/// step at another pitch, or by its right edge, so that it ends on another step.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RollDrag {
    Move { start: usize, to: usize, pitch: i64 },
    Stretch { start: usize, last: usize },
}

/// A change of a note's shape: refused in words where it cannot change.
fn reshaped(changed: Result<bool, Refused>, refusal: &str) -> Result<(), Refused> {
    match changed {
        Ok(true) => Ok(()),
        Ok(false) => Err(Refused::said(refusal.to_string())),
        Err(problem) => Err(problem),
    }
}

/// A sound cleared from a step of a pattern.
fn cleared(pattern: &mut Pattern, start: usize) -> Result<(), Refused> {
    pattern.clear_sound(start).map_err(Refused::from)
}

impl Document {
    /// A note of a pattern dragged, made on the pattern as it stood when the drag began, so that each step of the drag
    /// takes the place of the one before and a note passed over is left as it was; refused, the pattern as it was,
    /// where the note cannot go there.
    pub fn make_roll_drag(
        &mut self,
        name: &str,
        before: &Pattern,
        drag: RollDrag,
    ) -> Result<(), Refused> {
        let roll = Roll::of(self, name);
        let step_size = roll.step_size;
        match drag {
            RollDrag::Move { start, to, pitch } => {
                let (degree, octave, accidental) = roll.note_at(pitch);
                let note = StepNote { degree: Data::whole(degree), octave, accidental };
                let moved = NoteMove { start, to, note };
                self.change_pattern(name, |pattern| {
                    *pattern = before.clone();
                    notes::move_note(pattern, &moved, step_size)
                })
            }
            RollDrag::Stretch { start, last } => self.change_pattern(name, |pattern| {
                *pattern = before.clone();
                notes::stretch_note(pattern, start, last, step_size)
            }),
        }
    }

    /// An act of the piano roll made on a pattern where its cursor is, as one change; refused, the pattern as it was,
    /// where the act cannot be made there.
    pub fn make_roll_edit(
        &mut self,
        name: &str,
        at: &RollTarget,
        act: RollAct,
    ) -> Result<(), Refused> {
        self.change_pattern(name, |pattern| match act {
            RollAct::Place => match at.note_under_cursor {
                Some(start) => cleared(pattern, start),
                None => at.drawn(pattern),
            },
            RollAct::Erase => cleared(pattern, at.note_start()?),
            RollAct::Longer => {
                let start = at.note_start()?;
                let changed = notes::lengthen_note(pattern, start, at.step_size);
                reshaped(changed, errors::ERR_NO_ROOM_AFTER)
            }
            RollAct::Shorter => {
                let start = at.note_start()?;
                let changed = notes::shorten_note(pattern, start, at.step_size);
                reshaped(changed, errors::ERR_NOTE_IS_ONE_STEP)
            }
            RollAct::Split => {
                let inside = at.note_under_cursor.is_some_and(|start| start != at.step);
                if !inside {
                    return Err(Refused::said(errors::ERR_NOTHING_TO_SPLIT.to_string()));
                }
                reshaped(notes::split_note(pattern, at.step), errors::ERR_NOTHING_TO_SPLIT)
            }
            RollAct::SharpOrFlat => notes::cycle_accidental(pattern, at.note_start()?),
            RollAct::Grab => {
                let grabbed = Some(Data::Bool(!at.grabs));
                let stored = pattern.set_value(PatternRowWords::GRAB, at.note_start()?, grabbed);
                stored.map_err(Refused::from)
            }
        })
    }
}
