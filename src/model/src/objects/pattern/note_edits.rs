// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The piano roll's edits of a pattern's notes as operations: a note put where the cursor is or taken away, taken away,
//! lengthened or shortened by a step, split at the cursor, stepped sharp or flat, grabbed, or dragged by the pointer.

use std::ops::Range;

use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::refused::Refused;
use llamatron_math::mersenne_twister::MersenneTwister;
use llamatron_math::Rational;
use llamatron_strings::errors;
use llamatron_strings::text::window::ActionTitle;

use crate::addresses::scope::EditScope;
use crate::commands::operation::{Change, Operation, Request, Target};
use crate::commands::outcome::Outcome;
use crate::file::constants::file_format::PatternRowWords;
use crate::objects::pattern::notes::{self, value, NoteEnd, NoteMove, NoteSpan, StepNote};
use crate::objects::pattern::roll::{self, Roll};
use crate::objects::pattern::{entry_size_above, Pattern, ENTRY_SIZE};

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
/// starts on to its last, in place of what sounded there, the entry size long where the drag gives it no last step.
#[derive(Clone, Debug, PartialEq)]
pub enum DragShape {
    Move(NoteMove),
    Stretch { start: usize, end: NoteEnd },
    Draw { note: StepNote, start: usize, last: Option<usize> },
}

/// Space or ENTER: a note of the entry size put on the cursor's step, or the note the cursor is on taken away.
pub static PLACE_NOTE: Operation = Operation::on_cell(|scope, request, _| {
    on_note(scope, request, |pattern, place, sizes| match place.note_under_cursor {
        Some(start) => clear_sound(pattern, start),
        None => {
            let span = NoteSpan { step: place.step, length: sizes.entry, step_size: sizes.step };
            notes::draw_note(pattern, place.note.clone(), &span)
        }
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
        on_note(scope, request, |pattern, _, sizes| {
            let lengthen = |room| notes::lengthen_note(pattern, &room, sizes.step);
            reshape(room.map_or(Ok(false), lengthen), errors::ERR_NO_ROOM_AFTER)
        })
    }),
);

/// `[`: the note the cursor is on shortened by a step, or one of a step or less to a half and a quarter of the step;
/// refused where it is as short as it goes.
pub static SHORTEN_NOTE: Operation = Operation::immediate(
    ActionTitle::ADJUST,
    Change::Edit(|scope, request, _| {
        on_note(scope, request, |pattern, place, sizes| {
            let changed = notes::shorten_note(pattern, note_start(place)?, sizes.step);
            reshape(changed, errors::ERR_NOTE_IS_SHORTEST)
        })
    }),
);

/// Split: the note the cursor is inside split at the cursor's step; refused where a note starts on the step or off a
/// note.
pub static SPLIT_NOTE: Operation = Operation::immediate(
    ActionTitle::SPLIT,
    Change::Edit(|scope, request, _| {
        on_note(scope, request, |pattern, place, sizes| {
            let started_before = place.note_under_cursor.filter(|start| *start != place.step);
            let Some(start) = started_before else {
                return Err(Refused::said(errors::ERR_NOTHING_TO_SPLIT.to_string()));
            };
            let split = notes::split_note(pattern, start, place.step, sizes.step);
            reshape(split, errors::ERR_NOTHING_TO_SPLIT)
        })
    }),
);

/// Sharp or flat: the note the cursor is on stepped to its next accidental.
pub static SHARP_OR_FLAT: Operation = Operation::immediate(
    ActionTitle::SHARP_OR_FLAT,
    Change::Edit(|scope, request, _| {
        on_note(scope, request, |pattern, place, _| {
            notes::cycle_accidental(pattern, note_start(place)?)
        })
    }),
);

/// Grab: the note the cursor is on grabbed, or let go where it is grabbed.
pub static GRAB_NOTE: Operation = Operation::immediate(
    ActionTitle::GRAB,
    Change::Edit(|scope, request, _| {
        on_note(scope, request, |pattern, place, _| {
            let start = note_start(place)?;
            let grabs = value(pattern, PatternRowWords::GRAB, start).is_some_and(Data::is_true);
            let grabbed = Some(Data::Bool(!grabs));
            Ok(pattern.set_value(PatternRowWords::GRAB, start, grabbed)?)
        })
    }),
);

/// A note dragged by the pointer; refused, the pattern as it was, where the note cannot go there.
pub static DRAG_NOTE: Operation = Operation::on_cell(drag_note);

/// The lengths a note of the roll is put and changed by: the pattern's step, and the entry size a new note lasts.
pub(crate) struct NoteSizes {
    pub(crate) step: Rational,
    pub(crate) entry: Rational,
}

/// The lengths a note of a pattern's roll is put and changed by, a note put one step long where its instrument's hit
/// rings out on its own whatever its length; none where the set holds no such pattern.
pub(crate) fn note_sizes(scope: &mut EditScope<'_>, name: &str) -> Option<NoteSizes> {
    let held = scope.setlist.pattern(name)?;
    let (step, own_entry) = (scope.setlist.pattern_step_size(held), held.own(&ENTRY_SIZE));
    let plays_lengths = scope.read_scope().is_none_or(|read| roll::plays_lengths(read, name));
    let entry = match own_entry {
        _ if !plays_lengths => step,
        Some(entry) => entry,
        None => scope.song().map_or(step, |song| entry_size_above(song, step)),
    };
    Some(NoteSizes { step, entry })
}

/// An edit of the pattern a request's note place names, through the pattern's own methods, the note the cursor is on,
/// else the one put on its step, heard where its pitch was written; nothing for a request of anything else or a pattern
/// the set does not hold.
fn on_note(
    scope: &mut EditScope<'_>,
    request: &Request,
    edit: impl FnOnce(&mut Pattern, &NotePlace, NoteSizes) -> Result<(), Refused>,
) -> Result<Outcome, Refused> {
    let Target::Note(place) = &request.target else { return Ok(Outcome::default()) };
    let Some(sizes) = note_sizes(scope, &place.name) else { return Ok(Outcome::default()) };
    let Some(pattern) = scope.setlist.pattern_mut(&place.name) else {
        return Ok(Outcome::default());
    };
    let start = place.note_under_cursor.unwrap_or(place.step);
    pattern.edit_heard(start, |pattern| edit(pattern, place, sizes))
}

/// A note dragged, made on the pattern as it stood when the drag began.
fn drag_note(
    scope: &mut EditScope<'_>,
    request: &Request,
    _: &mut MersenneTwister,
) -> Result<Outcome, Refused> {
    let Target::NoteDrag(drag) = &request.target else { return Ok(Outcome::default()) };
    let Some(sizes) = note_sizes(scope, &drag.name) else { return Ok(Outcome::default()) };
    let Some(pattern) = scope.setlist.pattern_mut(&drag.name) else {
        return Ok(Outcome::default());
    };
    *pattern = drag.before.clone();
    match &drag.shape {
        DragShape::Move(moved) => {
            notes::move_note(pattern, moved, sizes.step)?;
            Ok(Outcome::hearing(drag.is_new_pitch.then_some(moved.to)))
        }
        DragShape::Stretch { start, end } => {
            stretch_note(scope, (&drag.name, *start), *end, sizes.step)?;
            Ok(Outcome::default())
        }
        DragShape::Draw { note, start, last } => {
            let to_last = |last: usize| sizes.step * Rational::whole((last + 1 - start) as i128);
            let length = last.map_or(sizes.entry, to_last);
            let span = NoteSpan { step: *start, length, step_size: sizes.step };
            notes::draw_note(pattern, note.clone(), &span)?;
            // A chord on the step takes the note's pitch and leaves its own length, which the drag then changes.
            if let Some(last) = *last {
                let end = NoteEnd { step: last, across: Rational::whole(1) };
                stretch_note(scope, (&drag.name, *start), end, sizes.step)?;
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
