// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The piano roll's edits of a pattern's notes as operations: a note put where the cursor is or taken away, taken away,
//! lengthened or shortened by a step, split at the cursor, made sharp, flat or natural, given a glide or an accent, or
//! dragged by the pointer.

use std::ops::Range;

use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::refused::Refused;
use llamatron_math::mersenne_twister::MersenneTwister;
use llamatron_math::Rational;
use llamatron_strings::text::window::ActionTitle;
use llamatron_strings::{errors, labels};

use crate::addresses::scope::EditScope;
use crate::commands::operation::{Change, Operation, Request, Target};
use crate::commands::outcome::Outcome;
use crate::file::constants::file_format::{Accidental, PatternRowWords};
use crate::objects::pattern::notes::{self, NewNote, NoteEnd, NoteMove, StepNote};
use crate::objects::pattern::roll::{self, Roll};
use crate::objects::pattern::rows::copied_value;
use crate::objects::pattern::{Pattern, STEP_SIZE};

/// Where the piano roll's cursor is on a pattern: its step, the start of the note whose row it is on, the start of the
/// note or chord drawn under it, else of the note sounding on its step on another row, and the note a note put there
/// would be.
#[derive(Clone, Debug, PartialEq)]
pub struct NotePlace {
    pub name: String,
    pub step: usize,
    pub note_under_cursor: Option<usize>,
    pub covering: Option<usize>,
    pub note: StepNote,
}

/// A note of a pattern dragged by the pointer, made on the pattern as it stood when the drag began, so that each step
/// of the drag takes the place of the one before and a note passed over is left as it was: moved by its body to start
/// on another step at another pitch, stretched by its right edge to end elsewhere, or drawn where none was.
#[derive(Clone, Debug, PartialEq)]
pub struct NoteDrag {
    pub name: String,
    pub before: Pattern,
    pub shape: DragShape,
    /// Whether this step of the drag moves the note to a pitch other than the one the step before left it on, so that
    /// a drag up or down is heard at each new pitch and a drag sideways is not (3530 A).
    pub is_new_pitch: bool,
}

/// How a dragged note changes: moved, stretched from the step it starts on to where it ends, or drawn from the step it
/// starts on to where it ends, in place of what sounded there, the entry size long where the drag gives it no end.
#[derive(Clone, Debug, PartialEq)]
pub enum DragShape {
    Move(NoteMove),
    Stretch { start: usize, end: NoteEnd },
    Draw { note: StepNote, start: usize, end: Option<NoteEnd> },
}

/// Space or ENTER: a note of the entry size put on the cursor's step, or the note the cursor is on taken away.
pub static PLACE_NOTE: Operation = Operation::on_cell(|scope, request, _| {
    on_note(scope, request, |pattern, place, defaults| match place.note_under_cursor {
        Some(start) => clear_sound(pattern, start),
        None => notes::draw_note(pattern, place.note.clone(), defaults.new_note(place.step)),
    })
});

/// `Bksp`: the note the cursor is on taken away.
pub static ERASE_NOTE: Operation = Operation::on_cell(|scope, request, _| {
    on_note(scope, request, |pattern, place, _| clear_sound(pattern, note_start(place)?))
});

/// `]`: the note the cursor is on lengthened by a step, past later notes of other pitches; refused where its pitch
/// starts again, at the pattern's end, and where no gate is as long.
pub static LENGTHEN_NOTE: Operation = Operation::immediate(
    ActionTitle::ADJUST,
    Change::Edit(|scope, request, _| {
        let Target::Note(place) = &request.target else { return Ok(Outcome::default()) };
        let room = note_room(scope, &place.name, note_start(place)?);
        on_note(scope, request, |pattern, _, defaults| {
            let lengthen = |room| notes::lengthen_note(pattern, &room, defaults.step);
            reshape(room.map_or(Ok(false), lengthen), errors::ERR_NO_ROOM_AFTER)
        })
    }),
);

/// `[`: the note the cursor is on shortened by a step, or one of a step or less to a half and a quarter of the step;
/// refused where it is as short as it goes.
pub static SHORTEN_NOTE: Operation = Operation::immediate(
    ActionTitle::ADJUST,
    Change::Edit(|scope, request, _| {
        on_note(scope, request, |pattern, place, defaults| {
            let changed = notes::shorten_note(pattern, note_start(place)?, defaults.step);
            reshape(changed, errors::ERR_NOTE_IS_SHORTEST)
        })
    }),
);

/// Split: the note the cursor is inside split at the cursor's step; refused where a note starts on the step or off a
/// note.
pub static SPLIT_NOTE: Operation = Operation::immediate(
    ActionTitle::SPLIT,
    Change::Edit(|scope, request, _| {
        on_note(scope, request, |pattern, place, defaults| {
            let started_before = place.note_under_cursor.filter(|start| *start != place.step);
            let Some(start) = started_before else {
                return Err(Refused::said(errors::ERR_NOTHING_TO_SPLIT.to_string()));
            };
            let split = notes::split_note(pattern, start, place.step, defaults.step);
            reshape(split, errors::ERR_NOTHING_TO_SPLIT)
        })
    }),
);

pub static TOGGLE_SHARP: Operation = Operation::immediate(
    ActionTitle::SHARP,
    Change::Edit(|scope, request, _| toggle_accidental(scope, request, Accidental::SHARP)),
);

pub static TOGGLE_FLAT: Operation = Operation::immediate(
    ActionTitle::FLAT,
    Change::Edit(|scope, request, _| toggle_accidental(scope, request, Accidental::FLAT)),
);

pub static TOGGLE_GLIDE: Operation = Operation::immediate(
    labels::MSG_GLIDE_PATTERN_ROW_LABEL,
    Change::Edit(|scope, request, _| toggle_row(scope, request, PatternRowWords::GLIDE)),
);

pub static TOGGLE_ACCENT: Operation = Operation::immediate(
    labels::MSG_ACCENT_PATTERN_ROW_LABEL,
    Change::Edit(|scope, request, _| toggle_row(scope, request, PatternRowWords::ACCENT)),
);

/// A note dragged by the pointer; refused, the pattern as it was, where the note cannot go there.
pub static DRAG_NOTE: Operation = Operation::on_cell(drag_note);

/// What a note of the roll is put and changed by: the pattern's step, the entry size a new note lasts, and the velocity
/// that its step stores, copied from the song.
pub(crate) struct NoteDefaults {
    pub(crate) step: Rational,
    pub(crate) entry: Rational,
    velocity: Option<Data>,
}

impl NoteDefaults {
    /// The defaults of a pattern, a note put one step long where its instrument's hit rings out on its own whatever its
    /// length; none where the set has no such pattern.
    pub(crate) fn of(scope: &EditScope<'_>, name: &str) -> Option<NoteDefaults> {
        let pattern = scope.setlist.pattern(name)?;
        let step = pattern.get(&STEP_SIZE);
        let read = scope.read_scope();
        let plays_lengths = read.is_none_or(|read| roll::plays_lengths(read, name));
        let entry = if plays_lengths { pattern.entry_size() } else { step };
        let velocity = read.and_then(|read| copied_value(PatternRowWords::VELOCITY, read.song()));
        Some(NoteDefaults { step, entry, velocity })
    }

    /// A new note on a step.
    pub(crate) fn new_note(&self, step: usize) -> NewNote {
        let (length, velocity) = (self.entry, self.velocity.clone());
        NewNote { step, length, step_size: self.step, velocity }
    }
}

/// An edit of the pattern a request's note place names, through the pattern's own methods, the note the cursor is on,
/// else the one put on its step, heard where its pitch was written; nothing for a request of anything else or a pattern
/// the set does not hold.
fn on_note(
    scope: &mut EditScope<'_>,
    request: &Request,
    edit: impl FnOnce(&mut Pattern, &NotePlace, NoteDefaults) -> Result<(), Refused>,
) -> Result<Outcome, Refused> {
    let Target::Note(place) = &request.target else { return Ok(Outcome::default()) };
    let Some(defaults) = NoteDefaults::of(scope, &place.name) else {
        return Ok(Outcome::default());
    };
    let Some(pattern) = scope.setlist.pattern_mut(&place.name) else {
        return Ok(Outcome::default());
    };
    let start = place.note_under_cursor.unwrap_or(place.step);
    pattern.edit_heard(start, |pattern| edit(pattern, place, defaults))
}

/// A note dragged, made on the pattern as it stood when the drag began.
fn drag_note(
    scope: &mut EditScope<'_>,
    request: &Request,
    _: &mut MersenneTwister,
) -> Result<Outcome, Refused> {
    let Target::NoteDrag(drag) = &request.target else { return Ok(Outcome::default()) };
    let Some(defaults) = NoteDefaults::of(scope, &drag.name) else { return Ok(Outcome::default()) };
    let Some(pattern) = scope.setlist.pattern_mut(&drag.name) else {
        return Ok(Outcome::default());
    };
    *pattern = drag.before.clone();
    match &drag.shape {
        DragShape::Move(moved) => {
            notes::move_note(pattern, moved, defaults.step)?;
            Ok(Outcome::hearing(drag.is_new_pitch.then_some(moved.to)))
        }
        DragShape::Stretch { start, end } => {
            stretch_note(scope, (&drag.name, *start), *end, defaults.step)?;
            Ok(Outcome::default())
        }
        DragShape::Draw { note, start, end } => {
            let length = end.map_or(defaults.entry, |end| {
                let steps = (end.length_from(*start, defaults.step) / defaults.step).ceil();
                defaults.step * Rational::whole(steps)
            });
            let new = NewNote { length, ..defaults.new_note(*start) };
            notes::draw_note(pattern, note.clone(), new)?;
            // The note takes the place of what is on every step it goes into, and then ends inside the last. A chord on
            // the step takes the note's pitch and leaves its own length, which this changes.
            if let Some(end) = *end {
                stretch_note(scope, (&drag.name, *start), end, defaults.step)?;
            }
            Ok(Outcome::default())
        }
    }
}

/// The note of a pattern of a name that starts on a step made to end where it is dragged, or as near to it as it can.
fn stretch_note(
    scope: &mut EditScope<'_>,
    (name, start): (&str, usize),
    end: NoteEnd,
    step_size: Rational,
) -> Result<(), Refused> {
    let room = note_room(scope, name, start);
    match (room, scope.setlist.pattern_mut(name)) {
        (Some(room), Some(pattern)) => notes::stretch_note(pattern, &room, end, step_size),
        _ => Ok(()),
    }
}

/// The steps the note of a pattern that starts on a step can last in, as the roll draws the notes; none where the set
/// does not hold the pattern or the song.
fn note_room(scope: &EditScope<'_>, name: &str, start: usize) -> Option<Range<usize>> {
    scope.setlist.pattern(name)?;
    Some(Roll::of(scope.read_scope()?, name).note_room(start))
}

fn toggle_accidental(
    scope: &mut EditScope<'_>,
    request: &Request,
    accidental: &str,
) -> Result<Outcome, Refused> {
    on_note(scope, request, |pattern, place, _| {
        notes::toggle_accidental(pattern, note_start(place)?, accidental)
    })
}

/// A row of switches turned on or off at the step where the note under the cursor starts.
fn toggle_row(
    scope: &mut EditScope<'_>,
    request: &Request,
    row: &'static str,
) -> Result<Outcome, Refused> {
    on_note(scope, request, |pattern, place, _| {
        let start = note_start(place)?;
        Ok(pattern.set_value(row, start, Some(notes::toggled(pattern, row, start)))?)
    })
}

/// The start of the note the cursor is on; refused where it is on none.
fn note_start(place: &NotePlace) -> Result<usize, Refused> {
    place.note_under_cursor.ok_or_else(|| Refused::said(errors::ERR_NO_NOTE_HERE.to_string()))
}

/// A change of a note's shape: refused in words where it cannot change.
fn reshape(changed: Result<bool, Refused>, refusal: &str) -> Result<(), Refused> {
    match changed {
        Ok(true) => Ok(()),
        Ok(false) => Err(Refused::said(refusal.to_string())),
        Err(problem) => Err(problem),
    }
}

/// A step's sound taken away.
fn clear_sound(pattern: &mut Pattern, start: usize) -> Result<(), Refused> {
    Ok(pattern.clear_sound(start)?)
}
