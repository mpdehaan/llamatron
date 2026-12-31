// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The edits that put a pattern's steps in another order: the manipulations that reverse, turn, shuffle and copy them and
//! put another pattern's among them, and Insert step and Remove step, each moving a note with the ties that lengthen it.

use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::value_error::NearestValueError;
use llamatron_math::mersenne_twister::MersenneTwister;
use llamatron_strings::text::fill;
use llamatron_strings::{errors, named};

use super::{blank, own_step_value, Pattern, MAX_STEPS, MIN_STEPS};
use crate::file::constants::file_format::{PatternRowWords, PatternWords, PATTERN_ROWS};
use crate::objects::generators::constants::generators;
use crate::objects::track_type::{TrackType, TRACK_TYPE};

/// How many times as long a pattern is once another is interleaved with it.
const INTERLEAVED: usize = 2;

/// The steps of a note, its first and then those its ties take, or the one step of a rest. The steps of a pattern's last
/// note go on with the ties on the pattern's first steps, which lengthen it on every repeat.
type NoteSteps = Vec<usize>;

/// A pattern's notes and rests around the one that a step is in.
struct NotesAround {
    before: Vec<NoteSteps>,
    at: NoteSteps,
    after: Vec<NoteSteps>,
}

impl NotesAround {
    fn split_after_note(self) -> (Vec<NoteSteps>, Vec<NoteSteps>) {
        ([self.before, vec![self.at]].concat(), self.after)
    }

    fn split_before_note(self) -> (Vec<NoteSteps>, Vec<NoteSteps>) {
        (self.before, [vec![self.at], self.after].concat())
    }
}

/// Notes in the opposite order, each playing forward still.
fn reversed(notes: Vec<NoteSteps>) -> Vec<NoteSteps> {
    notes.into_iter().rev().collect()
}

/// How many of a note's steps are on the pattern's first steps, after its last step.
fn steps_tied_around(note: &[usize]) -> usize {
    note.iter().filter(|step| **step < note[0]).count()
}

impl Pattern {
    /// The pattern's steps as its notes and its rests, in order.
    fn notes_and_rests(&self) -> Vec<NoteSteps> {
        let steps = self.steps as usize;
        let mut notes = Vec::new();
        let mut step = 0;
        while step < steps {
            let end = if self.has_sound(step) { self.tied_end(step) } else { step + 1 };
            notes.push((step..end).collect::<NoteSteps>());
            step = end;
        }
        let first_ties = (0..steps).take_while(|step| self.is_on(PatternRowWords::TIE, *step));
        let first_ties: Vec<usize> = first_ties.collect();
        let last_note = notes.last_mut().filter(|note| self.has_sound(note[0]));
        if let Some(last_note) = last_note {
            last_note.extend(&first_ties);
            notes.drain(..first_ties.len());
        }
        notes
    }

    fn notes_around(&self, step: usize) -> Result<NotesAround, NearestValueError> {
        self.check_step(step as i128)?;
        let mut notes = self.notes_and_rests();
        let place = notes.iter().position(|note| note.contains(&step)).unwrap_or_default();
        let at = notes.remove(place);
        let (before, after) = notes.into_iter().partition(|note| note[0] < step);
        Ok(NotesAround { before, at, after })
    }

    /// Make the pattern of some of its notes and rests, in an order, and return the old place of each step. The ties that
    /// the last of them has on the pattern's first steps stay there, and a tie that lengthens no note becomes a rest, so
    /// that it lengthens none in its new place.
    fn take_notes(&mut self, notes: &[NoteSteps]) -> Result<Vec<usize>, NearestValueError> {
        let mut order = notes.concat();
        order.rotate_right(notes.last().map_or(0, |last| steps_tied_around(last)));
        for note in notes.iter().filter(|note| note.len() == 1) {
            self.clear_tie(note[0]);
        }
        self.take_steps(&order)?;
        Ok(order)
    }

    fn take_parts(
        &mut self,
        first: Vec<NoteSteps>,
        second: Vec<NoteSteps>,
    ) -> Result<(), NearestValueError> {
        self.take_notes(&[first, second].concat()).map(|_| ())
    }

    /// Start the note that a step is a tie of again on that step, so that what comes before the step can go.
    pub(super) fn restart_tied_note(&mut self, step: usize) {
        let notes = self.notes_and_rests();
        if let Some(note) = notes.iter().find(|note| note[1..].contains(&step)) {
            self.copy_note_without_length(note[0], step);
        }
    }

    /// Put an empty step before a step, or at the end where step is the number of steps; inside a long note it is a tie,
    /// so that the note lasts one step longer.
    pub fn insert_step(&mut self, step: usize) -> Result<(), NearestValueError> {
        self.check_place(step)?;
        let next = step % self.steps as usize;
        let is_in_note = self.notes_and_rests().iter().any(|note| note[1..].contains(&next));
        for (row, values) in PATTERN_ROWS.iter().zip(self.rows.iter_mut()) {
            if let Some(values) = values.as_mut() {
                values.insert(step, blank(row));
            }
        }
        self.hits.insert_step(step);
        self.steps += 1;
        self.hold(PatternRowWords::TIE, step, Data::Bool(is_in_note));
        Ok(())
    }

    /// Take a step out, which a pattern with only one step cannot do; a long note that loses its first step starts on its
    /// next.
    pub fn remove_step(&mut self, step: usize) -> Result<(), NearestValueError> {
        self.check_step(step as i128)?;
        if self.steps <= MIN_STEPS as i128 {
            return Err(NearestValueError::new(named(
                errors::ERR_BAD_STEPS,
                &[
                    (fill::LOWEST, MIN_STEPS.into()),
                    (fill::VALUE, ((self.steps - 1) as i64).into()),
                ],
            )));
        }
        if self.has_sound(step) {
            self.restart_tied_note((step + 1) % self.steps as usize);
        }
        for values in self.rows.iter_mut().flatten() {
            values.remove(step);
        }
        self.hits.remove_step(step);
        self.steps -= 1;
        Ok(())
    }

    /// Add its notes again after the last, backwards, so that it plays forward and then back and is twice as long.
    pub fn mirror(&mut self) -> Result<(), NearestValueError> {
        let notes = self.notes_and_rests();
        self.take_parts(notes.clone(), reversed(notes))
    }

    /// The notes and rests that sound on the steps from first through last, whole.
    fn notes_on(&self, first: usize, last: usize) -> Result<Vec<NoteSteps>, NearestValueError> {
        self.check_step(first as i128)?;
        self.check_step(last as i128)?;
        let mut notes = self.notes_and_rests();
        notes.retain(|note| note[0] <= last && note.iter().any(|step| *step >= first));
        Ok(notes)
    }

    /// How many steps a copy of the notes on the steps from first through last has.
    pub(super) fn copied_steps(
        &self,
        first: usize,
        last: usize,
    ) -> Result<usize, NearestValueError> {
        Ok(self.notes_on(first, last)?.concat().len())
    }

    /// Add a copy of the notes on the steps from first through last after the last step.
    pub fn repeat_at_end(&mut self, first: usize, last: usize) -> Result<(), NearestValueError> {
        self.take_parts(self.notes_and_rests(), self.notes_on(first, last)?)
    }

    /// Put a copy of the notes on the steps from first through last before the first step.
    pub fn repeat_at_start(&mut self, first: usize, last: usize) -> Result<(), NearestValueError> {
        self.take_parts(self.notes_on(first, last)?, self.notes_and_rests())
    }

    /// Turn the pattern so many steps to the left, or to the right when negative. A long note that goes past an end goes
    /// on at the other, as the pattern repeats.
    pub fn roll(&mut self, steps: i64) -> Result<(), NearestValueError> {
        let count = self.steps as i64;
        let order: Vec<usize> =
            (0..count).map(|step| (step + steps).rem_euclid(count) as usize).collect();
        self.take_steps(&order)
    }

    /// Move the first note or rest after the one that a step is in.
    pub fn roll_through(&mut self, step: usize) -> Result<(), NearestValueError> {
        let (mut turned, after) = self.notes_around(step)?.split_after_note();
        turned.rotate_left(1);
        self.take_parts(turned, after)
    }

    /// Move the last note or rest before the one that a step is in.
    pub fn roll_from(&mut self, step: usize) -> Result<(), NearestValueError> {
        let (before, mut turned) = self.notes_around(step)?.split_before_note();
        turned.rotate_right(1);
        self.take_parts(before, turned)
    }

    pub fn reverse_after(&mut self, step: usize) -> Result<(), NearestValueError> {
        let (through, after) = self.notes_around(step)?.split_after_note();
        self.take_parts(through, reversed(after))
    }

    pub fn reverse_before(&mut self, step: usize) -> Result<(), NearestValueError> {
        let (before, from) = self.notes_around(step)?.split_before_note();
        self.take_parts(reversed(before), from)
    }

    pub fn reverse(&mut self) -> Result<(), NearestValueError> {
        self.take_parts(reversed(self.notes_and_rests()), Vec::new())
    }

    /// Swap what's before a step's note with what's after it, and return the old place of each step.
    pub fn pivot_around(&mut self, step: usize) -> Result<Vec<usize>, NearestValueError> {
        let NotesAround { before, at, after } = self.notes_around(step)?;
        self.take_notes(&[after, vec![at], before].concat())
    }

    pub fn shuffle(&mut self, random: &mut MersenneTwister) -> Result<(), NearestValueError> {
        let mut notes = self.notes_and_rests();
        random.shuffle(&mut notes);
        self.take_parts(notes, Vec::new())
    }

    /// Put a step's note and every one after it in a random order among themselves.
    pub fn shuffle_from(
        &mut self,
        step: usize,
        random: &mut MersenneTwister,
    ) -> Result<(), NearestValueError> {
        let (before, mut shuffled) = self.notes_around(step)?.split_before_note();
        random.shuffle(&mut shuffled);
        self.take_parts(before, shuffled)
    }

    /// Put a step's note and every one before it in a random order among themselves.
    pub fn shuffle_through(
        &mut self,
        step: usize,
        random: &mut MersenneTwister,
    ) -> Result<(), NearestValueError> {
        let (mut shuffled, after) = self.notes_around(step)?.split_after_note();
        random.shuffle(&mut shuffled);
        self.take_parts(shuffled, after)
    }

    /// Move the notes earlier and later among the rests, at random: the notes stay in their order and at their lengths,
    /// and every rest is still there, somewhere else.
    pub fn randomize_rhythm(
        &mut self,
        random: &mut MersenneTwister,
    ) -> Result<(), NearestValueError> {
        let (notes, rests): (Vec<NoteSteps>, Vec<NoteSteps>) =
            self.notes_and_rests().into_iter().partition(|note| self.has_sound(note[0]));
        let note_count = notes.len();
        let mut places: Vec<usize> = (0..note_count + rests.len()).collect();
        random.shuffle(&mut places);
        let (mut notes, mut rests) = (notes.into_iter(), rests.into_iter());
        let next = |place| if place < note_count { notes.next() } else { rests.next() };
        let moved = places.into_iter().filter_map(next).collect();
        self.take_parts(moved, Vec::new())
    }

    /// Whether another pattern's steps can be put among its own: both are of one kind, and neither is a kit's.
    pub(super) fn mixes_with(&self, other: &Pattern) -> bool {
        self.get(&TRACK_TYPE) == other.get(&TRACK_TYPE) && self.get(&TRACK_TYPE) != TrackType::Kit
    }

    /// Put another pattern's notes among its own, after each of its own as many steps of the other's as it has itself, so
    /// that it is twice as long: the other's notes are read round and round, the last cut short where it is too long.
    /// The other is not changed. Returns the old place of each step, the other's steps after the pattern's.
    pub fn interleave(&mut self, other: &Pattern) -> Result<Vec<usize>, NearestValueError> {
        let steps = self.steps as usize;
        self.check_mixing(other, steps * INTERLEAVED)?;
        let own = self.notes_and_rests();
        let others = self.append(other);
        let mut others = others.iter().cycle();
        let mut woven = Vec::new();
        let (mut own_steps, mut other_steps) = (0, 0);
        for note in own {
            own_steps += note.len();
            woven.push(note);
            while other_steps < own_steps {
                let next = others.next().into_iter().flatten().take(steps - other_steps);
                let next: NoteSteps = next.copied().collect();
                other_steps += next.len();
                woven.push(next);
            }
        }
        self.take_notes(&woven)
    }

    /// Add another pattern's steps after its own last, or before the note on the step at a place, 0 for before its first;
    /// the other is not changed. Returns the old place of each step, the other's steps after the pattern's.
    pub fn splice(
        &mut self,
        other: &Pattern,
        at: Option<usize>,
    ) -> Result<Vec<usize>, NearestValueError> {
        let at = at.unwrap_or(self.steps as usize);
        self.check_place(at)?;
        self.check_mixing(other, (self.steps + other.steps) as usize)?;
        let mut notes = self.notes_and_rests();
        let is_before = |note: &NoteSteps| note.iter().all(|step| *step < at);
        let place = notes.iter().take_while(|note| is_before(note)).count();
        notes.splice(place..place, self.append(other));
        self.take_notes(&notes)
    }

    /// Refuse another pattern whose steps cannot be put among its own, or that makes it longer than a pattern can be.
    fn check_mixing(&self, other: &Pattern, steps: usize) -> Result<(), NearestValueError> {
        if steps > MAX_STEPS as usize || !self.mixes_with(other) {
            return Err(NearestValueError::new(errors::ERR_PATTERN_CANNOT_INTERLEAVE.to_string()));
        }
        Ok(())
    }

    /// Refuse a place that is neither a step's nor the end's.
    fn check_place(&self, step: usize) -> Result<(), NearestValueError> {
        if step as i128 > self.steps {
            return Err(NearestValueError::new(named(
                errors::ERR_PATTERN_NO_SUCH_STEP,
                &[
                    (generators::STEP, (step as i64).into()),
                    (PatternWords::STEPS, (self.steps as i64).into()),
                ],
            )));
        }
        Ok(())
    }

    /// Add another pattern's steps after its own last as they are, and return the other's notes and rests by the steps
    /// they are on now.
    fn append(&mut self, other: &Pattern) -> Vec<NoteSteps> {
        let (steps, others) = (self.steps as usize, other.steps as usize);
        for (place, row) in PATTERN_ROWS.iter().enumerate() {
            if self.rows[place].is_none() && other.rows[place].is_none() {
                continue;
            }
            let values = self.rows[place].get_or_insert_with(|| vec![blank(row); steps]);
            match &other.rows[place] {
                Some(added) => values.extend(added.iter().map(own_step_value)),
                None => values.resize(steps + others, blank(row)),
            }
        }
        self.steps += other.steps;
        let moved = |note: NoteSteps| note.into_iter().map(|step| step + steps).collect();
        other.notes_and_rests().into_iter().map(moved).collect()
    }
}
