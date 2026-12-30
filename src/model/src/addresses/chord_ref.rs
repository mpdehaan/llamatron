// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The address of the chord on a step of a melodic pattern: its settings, its words and the notes it sounds.

use std::borrow::Cow;

use llamatron_core::data::Data;
use llamatron_core::editing::value_error::ValueError;
use llamatron_music_theory::constants::units::HALF_STEPS_PER_OCTAVE;

use crate::addresses::addressed::AddressedObject;
use crate::addresses::rows_address::RowsAddress;
use crate::addresses::scope::{EditScope, ReadScope};
use crate::file::constants::file_format::PatternRowWords;
use crate::fundamentals::chord_text::{key_name, ChordInWords};
use crate::objects::pattern::chord_settings::ChordSettings;
use crate::objects::pattern::chord_tones::{sounding_half_steps, step_scale, value_text};
use crate::objects::pattern::notes::{pattern_chord_scale, value};
use crate::objects::pattern::rows::MIN_DEGREE;
use crate::objects::pattern::Pattern;
use crate::values::note::semitones_above_c;

/// The chord on a step, counted from 0, of a pattern, by the pattern's name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChordRef {
    pub pattern: String,
    pub step: usize,
}

/// A note that a chord sounds: its half steps above the C under the octave its step plays in, and its name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChordNote {
    pub key: i64,
    pub name: String,
}

impl ChordRef {
    fn pattern<'a>(&self, scope: ReadScope<'a>) -> Option<&'a Pattern> {
        let pattern = scope.setlist().pattern(&self.pattern)?;
        (!pattern.is_drum() && pattern.has_sound(self.step)).then_some(pattern)
    }

    /// The chord in words, its scale known where every clip that plays the pattern has the same one; none where the step
    /// has no note.
    pub fn words(&self, scope: ReadScope<'_>) -> Option<ChordInWords> {
        let (pattern, step) = (self.pattern(scope)?, self.step);
        let degree = value(pattern, PatternRowWords::DEGREE, step).and_then(Data::as_i64);
        let scale = pattern_chord_scale(scope.setlist(), scope.song(), &self.pattern);
        let tensions = value(pattern, PatternRowWords::TENSION, step).and_then(Data::as_list);
        let names = tensions.unwrap_or_default().iter().filter_map(Data::as_str);
        Some(ChordInWords {
            scale: scale.filter(|_| degree.is_some()),
            degree: degree.unwrap_or(MIN_DEGREE),
            accidental: value_text(pattern, PatternRowWords::ACCIDENTAL, step),
            kind: value_text(pattern, PatternRowWords::CHORD_SCALE, step),
            symbol: value_text(pattern, PatternRowWords::CHORD, step),
            tensions: names.map(str::to_string).collect(),
            doubling: value_text(pattern, PatternRowWords::DOUBLE, step),
        })
    }

    /// The notes that the chord sounds, with its Omit and its Bass; none where no scale tells what they are.
    pub fn sounding_notes(&self, scope: ReadScope<'_>) -> Vec<ChordNote> {
        let Some(pattern) = self.pattern(scope) else { return Vec::new() };
        let known = pattern_chord_scale(scope.setlist(), scope.song(), &self.pattern);
        let Some(scale) = step_scale(pattern, self.step, known.as_ref()) else {
            return Vec::new();
        };
        let spelled = self.words(scope).map_or_else(Vec::new, |words| words.note_names());
        let named = |half_steps: i64| {
            let key = scale.root_key() + half_steps;
            let is_on_key = |name: &&String| {
                semitones_above_c(name)
                    .is_some_and(|above| (key - above).rem_euclid(HALF_STEPS_PER_OCTAVE) == 0)
            };
            let own_name = spelled.iter().find(is_on_key);
            let name = own_name.map_or_else(|| key_name(Some(&scale), key), String::clone);
            ChordNote { key, name }
        };
        sounding_half_steps(pattern, self.step, &scale).into_iter().map(named).collect()
    }
}

impl AddressedObject for ChordRef {
    type Object = ChordSettings;

    type Context<'a> = ();

    fn address(&self) -> RowsAddress {
        RowsAddress::Chord(self.clone())
    }

    fn object<'a>(&'a self, scope: ReadScope<'a>) -> Option<(Cow<'a, ChordSettings>, ())> {
        let pattern = self.pattern(scope)?;
        Some((Cow::Owned(ChordSettings::from_step(pattern, self.step)), ()))
    }

    fn change_in(
        &self,
        edited: &mut EditScope<'_>,
        change: impl FnOnce(&mut ChordSettings) -> Result<(), ValueError>,
    ) -> Result<(), ValueError> {
        let Some(pattern) = edited.setlist.pattern_mut(&self.pattern) else { return Ok(()) };
        let mut chord = ChordSettings::from_step(pattern, self.step);
        change(&mut chord)?;
        let written =
            pattern.edit_heard(self.step, |pattern| chord.write_to(pattern, self.step))?;
        edited.heard_note = written.heard_note;
        Ok(())
    }
}
