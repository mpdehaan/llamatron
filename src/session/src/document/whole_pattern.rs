// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A pattern's page's edits of the whole pattern, for every front end: what they act on, its size, Reconfigure's
//! choices and settings, and another pattern loaded over it.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::value_error::ValueError;
use llamatron_math::Rational;
use llamatron_model::file::constants::file_format::{SetSectionWords, STEP_SIZE_CHOICES};
use llamatron_model::objects::choices::step_direction::StepDirection;
use llamatron_model::objects::pattern::{
    Pattern, DIRECTION, ENTRY_SIZE, MAX_SCALE_LENGTH, MAX_STEPS, MAX_STEP_SIZE, MIN_SCALE_LENGTH,
    MIN_STEPS, SCALE_LENGTH, STEP_SIZE, TIME_SIGNATURE,
};
use llamatron_model::objects::track_type::{TrackType, TRACK_TYPE};
use llamatron_model::values::tables::time_signature::{MAX_BEATS, MIN_BEATS, UNITS_LISTED};
use llamatron_model::values::time_signature::TimeSignature;
use llamatron_strings::{errors, legends, messages};

use crate::document::settings::sorted_names;
use crate::document::typed::{typed_length, WholeRange};
use crate::document::Document;
use crate::music::patterns::{scale_half_steps, scales_of_pattern};
use crate::prelude::*;

/// The pattern a whole-pattern edit acts on, as its page stands: its name, the step under the cursor, its count of
/// steps, its kind, its default octave, the length of the scale it plays in (none for drums or a pattern in no scale)
/// and the length of its steps.
#[derive(Clone, Debug, PartialEq)]
pub struct WholePattern {
    pub name: String,
    pub step: usize,
    pub steps: usize,
    pub kind: TrackType,
    pub default_octave: i64,
    pub scale_size: Option<i64>,
    pub step_size: Rational,
}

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

/// The entry sizes a pattern's Entry size offers after the song's: every step size a step may have.
pub fn entry_sizes() -> Vec<Rational> {
    STEP_SIZE_CHOICES.iter().filter_map(|choice| Rational::parse(choice).ok()).collect()
}

/// The steps a pattern may have, as Size asks for them.
pub const STEPS_RANGE: WholeRange =
    WholeRange { lowest: MIN_STEPS, highest: MAX_STEPS, refusal: errors::ERR_STEPS_OUT_OF_RANGE };

impl Document {
    /// A pattern as a whole-pattern edit acts on it, the cursor on a step.
    pub fn whole_pattern(&self, name: &str, step: usize) -> Option<WholePattern> {
        let setlist = self.setlist();
        let pattern = setlist.pattern(name)?;
        let kind = pattern.get(&TRACK_TYPE);
        let scale = scales_of_pattern(setlist, self.song(), name).into_iter().next();
        let scale_size = scale
            .filter(|_| !kind.is_drum())
            .map(|scale| scale_half_steps(setlist, &scale).len() as i64);
        Some(WholePattern {
            name: name.to_string(),
            step,
            steps: pattern.step_count() as usize,
            kind,
            default_octave: setlist.pattern_default_octave(pattern),
            scale_size,
            step_size: setlist.pattern_step_size(pattern),
        })
    }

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

    /// Sets a pattern's entry size; none gives it back to the song's.
    pub fn set_entry_size(&mut self, name: &str, size: Option<Rational>) -> Result<(), String> {
        self.change_pattern(name, |pattern| {
            pattern.set(&ENTRY_SIZE, size).map_err(ValueError::into_message)
        })
    }

    /// The set's other patterns, by name.
    pub fn other_pattern_names(&self, name: &str) -> Vec<String> {
        let names: Vec<String> = self.names_of(SetSectionWords::PATTERNS);
        sorted_names(&names.into_iter().filter(|each| each != name).collect::<Vec<_>>())
    }

    /// The patterns that may be loaded over a pattern: the set's others of its kind, by name.
    pub fn patterns_to_load_over(&self, name: &str) -> Vec<String> {
        let kind = self.setlist().pattern(name).map(|pattern| pattern.get(&TRACK_TYPE));
        let of_kind = |other: &String| {
            self.setlist().pattern(other).map(|pattern| pattern.get(&TRACK_TYPE)) == kind
        };
        self.other_pattern_names(name).into_iter().filter(of_kind).collect()
    }

    /// The question asked before loading another pattern over one with notes, which they would replace; none where it
    /// has none.
    pub fn load_over_question(&self, name: &str, other: &str) -> Option<String> {
        let has_notes = self.setlist().pattern(name).is_some_and(Pattern::has_note_steps);
        let shown = crate::music::patterns::shown_pattern_name(name);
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

    /// Sets a pattern's step size from text typed, the set's taking over where it is empty.
    pub fn type_step_size(&mut self, name: &str, text: &str) -> Result<(), String> {
        let longest = Rational::whole(MAX_STEP_SIZE as i128);
        let size = match text.trim() {
            "" => None,
            typed => Some(typed_length(typed, longest)?),
        };
        self.change_pattern(name, |pattern| {
            pattern.set(&STEP_SIZE, size).map_err(ValueError::into_message)
        })
    }

    /// Sets a pattern's time signature from text typed, the song's taking over where it is empty.
    pub fn type_time_signature(&mut self, name: &str, text: &str) -> Result<(), String> {
        let text = text.trim();
        let signature = if text.is_empty() {
            None
        } else {
            let words = [
                (fill::TEXT, text.into()),
                (fill::LOWEST, MIN_BEATS.into()),
                (fill::HIGHEST, MAX_BEATS.into()),
                (fill::UNITS, UNITS_LISTED.into()),
            ];
            let typed = TimeSignature::from_text(text);
            Some(typed.map_err(|_| named(errors::ERR_TYPED_NOT_A_TIME_SIGNATURE, &words))?)
        };
        self.change_pattern(name, |pattern| {
            pattern.set(&TIME_SIGNATURE, signature).map_err(ValueError::into_message)
        })
    }

    /// Sets the way a pattern plays its steps, left out where it is the way a pattern plays when it leaves it out.
    pub fn set_pattern_direction(
        &mut self,
        name: &str,
        direction: StepDirection,
    ) -> Result<(), String> {
        let chosen = Some(direction).filter(|chosen| *chosen != DIRECTION.default_value());
        self.change_pattern(name, |pattern| {
            pattern.set(&DIRECTION, chosen).map_err(ValueError::into_message)
        })
    }

    /// Sets the length of scale a pattern is written for, any where none.
    pub fn set_pattern_scale_length(
        &mut self,
        name: &str,
        length: Option<i64>,
    ) -> Result<(), String> {
        self.change_pattern(name, |pattern| {
            pattern.set(&SCALE_LENGTH, length).map_err(ValueError::into_message)
        })
    }
}

/// The lengths of scale a pattern may be written for, after any.
pub fn scale_lengths() -> Vec<i64> {
    (MIN_SCALE_LENGTH..=MAX_SCALE_LENGTH).collect()
}
