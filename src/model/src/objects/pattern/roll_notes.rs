// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The notes drawn on the piano roll's rows, a chord's each on its own, over the steps each sounds for.

use std::collections::BTreeMap;

use llamatron_math::Rational;

use crate::objects::pattern::note_ends::{end_at_next_starts, EndedNote};

/// A note drawn on a row: the row's pitch, the step it starts on, and where it ends, in steps from the pattern's start.
#[derive(Clone, Copy, Debug)]
pub struct RollNote {
    pitch: i64,
    first_step: usize,
    end: Rational,
}

impl RollNote {
    /// A note of a pitch that starts on a step and lasts so many steps, unless its pitch starts again sooner.
    pub(super) fn new(pitch: i64, first_step: usize, steps: Rational) -> RollNote {
        RollNote { pitch, first_step, end: Rational::whole(first_step as i128) + steps }
    }

    /// The row it is drawn on.
    pub fn pitch(&self) -> i64 {
        self.pitch
    }

    /// Where it ends, in steps from the pattern's start.
    pub fn end(&self) -> Rational {
        self.end
    }

    pub fn first_step(&self) -> usize {
        self.first_step
    }

    /// The last step it sounds in, perhaps only in part.
    pub fn last_step(&self) -> usize {
        (self.end.ceil() as usize).saturating_sub(1).max(self.first_step)
    }

    /// How much of its last step it sounds for, where it ends inside it.
    pub fn part_of_last_step(&self) -> Option<Rational> {
        let part = self.end - Rational::whole(self.end.floor());
        (part != Rational::ZERO).then_some(part)
    }
}

impl EndedNote for RollNote {
    fn pitch(&self) -> i64 {
        self.pitch
    }

    fn start(&self) -> Rational {
        Rational::whole(self.first_step as i128)
    }

    fn end_mut(&mut self) -> &mut Rational {
        &mut self.end
    }
}

/// The notes of the piano roll by their row and the step they start on, no two of a row overlapping.
#[derive(Default)]
pub(super) struct RollNotes(BTreeMap<(i64, usize), RollNote>);

impl RollNotes {
    /// Notes in the order they start, each ended where its pitch starts again.
    pub(super) fn new(mut notes: Vec<RollNote>) -> RollNotes {
        end_at_next_starts(&mut notes);
        RollNotes(notes.into_iter().map(|note| ((note.pitch, note.first_step), note)).collect())
    }

    /// The note of a row that sounds in a step.
    pub(super) fn on(&self, pitch: i64, step: usize) -> Option<&RollNote> {
        let (_, note) = self.0.range((pitch, 0)..=(pitch, step)).next_back()?;
        (note.last_step() >= step).then_some(note)
    }

    /// The notes of a row, in the order they start.
    pub(super) fn on_row(&self, pitch: i64) -> impl Iterator<Item = &RollNote> {
        self.0.range((pitch, 0)..=(pitch, usize::MAX)).map(|(_, note)| note)
    }

    /// Every note, row by row from the lowest, each row's in the order they start.
    pub(super) fn iter(&self) -> impl Iterator<Item = &RollNote> {
        self.0.values()
    }

    /// The notes that start on a step, a chord's all.
    pub(super) fn starting_on(&self, step: usize) -> impl Iterator<Item = &RollNote> {
        self.0.values().filter(move |note| note.first_step == step)
    }
}
