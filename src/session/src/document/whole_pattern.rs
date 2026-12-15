// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A pattern's page's edits of the whole pattern, for every front end: its size, Reconfigure's choices, and another
//! pattern loaded over it.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::typed::WholeRange;
use llamatron_math::Rational;
use llamatron_model::objects::pattern::notes::scales_of_pattern;
use llamatron_model::objects::pattern::whole_pattern::other_pattern_names;
use llamatron_model::objects::pattern::{
    Pattern, ENTRY_SIZE, MAX_SCALE_LENGTH, MAX_STEPS, MIN_SCALE_LENGTH, MIN_STEPS,
};
use llamatron_model::objects::track_type::{TrackType, TRACK_TYPE};
use llamatron_strings::{errors, legends, messages};

use crate::document::Document;
use crate::prelude::*;

/// What Reconfigure changes, in the order its list offers them; Scale length only on a melodic pattern.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reconfiguration {
    LoadOver,
    StepSize,
    TimeSignature,
    Direction,
    ScaleLength,
}

impl Reconfiguration {
    const ALL: [Reconfiguration; 5] = [
        Reconfiguration::LoadOver,
        Reconfiguration::StepSize,
        Reconfiguration::TimeSignature,
        Reconfiguration::Direction,
        Reconfiguration::ScaleLength,
    ];

    /// The choice as Reconfigure's list words it.
    pub fn label(self) -> &'static str {
        match self {
            Reconfiguration::LoadOver => legends::MSG_LOAD_OVER_WHAT,
            Reconfiguration::StepSize => legends::MSG_STEP_SIZE_WHAT,
            Reconfiguration::TimeSignature => legends::MSG_TIME_SIGNATURE_WHAT,
            Reconfiguration::Direction => legends::MSG_DIRECTION_WHAT,
            Reconfiguration::ScaleLength => legends::MSG_SCALE_LENGTH_WHAT,
        }
    }

    /// The choices Reconfigure offers a pattern of a kind.
    pub fn offered(kind: TrackType) -> Vec<Reconfiguration> {
        let melodic =
            |choice: &Reconfiguration| *choice != Reconfiguration::ScaleLength || !kind.is_drum();
        Reconfiguration::ALL.into_iter().filter(melodic).collect()
    }
}

/// The entry sizes a pattern's Entry size offers after the song's: every length its setting offers.
pub fn entry_sizes() -> Vec<Rational> {
    ENTRY_SIZE.kind().lengths()
}

/// The steps a pattern may have, as Size asks for them.
pub const STEPS_RANGE: WholeRange =
    WholeRange { lowest: MIN_STEPS, highest: MAX_STEPS, refusal: errors::ERR_STEPS_OUT_OF_RANGE };

impl Document {
    /// Changes a pattern through its own methods; refused, the pattern as it was, where they refuse. A name the set
    /// holds no pattern by changes nothing.
    pub fn change_pattern(
        &mut self,
        name: &str,
        change: impl FnOnce(&mut Pattern) -> Result<(), String>,
    ) -> Result<(), String> {
        let Some(mut changed) = self.setlist().pattern(name).cloned() else {
            return Ok(());
        };
        change(&mut changed)?;
        self.change_set(|setlist| {
            if let Some(pattern) = setlist.pattern_mut(name) {
                *pattern = changed;
            }
        });
        Ok(())
    }

    /// How many steps from a count on hold anything, which a pattern cut to that count would lose.
    pub fn steps_lost(&self, name: &str, steps: i64) -> usize {
        let pattern = self.setlist().pattern(name);
        pattern.map_or(0, |pattern| pattern.steps_with_anything_from(steps as usize))
    }

    /// The question asked before cutting a pattern to fewer steps would lose some that hold anything; none where it
    /// loses none.
    pub fn shortening_question(&self, name: &str, steps: i64) -> Option<String> {
        let lost = self.steps_lost(name, steps);
        (lost > 0).then(|| {
            llamatron_model::objects::setlist::uses::counted(lost, messages::MSG_SHORTEN_QUESTION)
        })
    }

    pub fn set_pattern_steps(&mut self, name: &str, steps: i64) -> Result<(), String> {
        self.change_pattern(name, |pattern| {
            pattern.set_steps(i128::from(steps)).map_err(|problem| problem.error.into_message())
        })
    }

    /// Puts a blank step into a pattern before a step, the steps after it moving on one.
    pub fn insert_pattern_step(&mut self, name: &str, step: usize) -> Result<(), String> {
        self.change_pattern(name, |pattern| {
            pattern.insert_step(step).map_err(|problem| problem.error.into_message())
        })
    }

    /// Takes a step out of a pattern, the steps after it moving back one.
    pub fn remove_pattern_step(&mut self, name: &str, step: usize) -> Result<(), String> {
        self.change_pattern(name, |pattern| {
            pattern.remove_step(step).map_err(|problem| problem.error.into_message())
        })
    }

    /// The patterns that may be loaded over a pattern: the set's others of its kind, by name.
    pub fn patterns_to_load_over(&self, name: &str) -> Vec<String> {
        let kind = self.setlist().pattern(name).map(|pattern| pattern.get(&TRACK_TYPE));
        let of_kind = |other: &String| {
            self.setlist().pattern(other).map(|pattern| pattern.get(&TRACK_TYPE)) == kind
        };
        other_pattern_names(self.setlist(), name).into_iter().filter(of_kind).collect()
    }

    /// The question asked before loading another pattern over one with notes, which they would replace; none where it
    /// has none.
    pub fn load_over_question(&self, name: &str, other: &str) -> Option<String> {
        let has_notes = self.setlist().pattern(name).is_some_and(Pattern::has_note_steps);
        let shown =
            llamatron_model::objects::pattern::notes::shown_pattern_name(self.setlist(), name);

        let words = [(fill::NAME, shown.as_str().into()), (fill::OTHER, other.into())];
        has_notes.then(|| named(messages::MSG_LOAD_OVER_QUESTION, &words))
    }

    /// Loads another pattern over one, a preview taking the scale the other plays in.
    pub fn load_pattern_over(&mut self, name: &str, other: &str) -> Result<(), String> {
        let setlist = self.setlist();
        let is_drum = setlist.pattern(other).is_some_and(Pattern::is_drum);
        let scales = scales_of_pattern(setlist, self.song(), other);
        let scale = scales.first().filter(|_| !is_drum).cloned();
        self.load_over(name, other, scale.as_deref())
    }
}

/// The lengths of scale a pattern may be written for, after any.
pub fn scale_lengths() -> Vec<i64> {
    (MIN_SCALE_LENGTH..=MAX_SCALE_LENGTH).collect()
}
