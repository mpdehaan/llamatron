// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Converts between a pattern's notes and the piano roll's rows, and gives each row its label.

use std::collections::{BTreeMap, BTreeSet};

use llamatron_core::data::Data;
use llamatron_math::Rational;
use llamatron_music_theory::constants::characters;
use llamatron_music_theory::constants::units::HALF_STEPS_PER_OCTAVE;
use llamatron_strings::{fill, labels, marks, named};

use crate::addresses::scope::ReadScope;
use crate::file::constants::file_format;
use crate::file::constants::file_format::PatternRowWords;
use crate::objects::pattern::chord_tones::chord_tones;
use crate::objects::pattern::notes::{
    self, covering_notes, pattern_octave_range, pattern_scale, scale_half_steps, scale_root, value,
};
use crate::objects::pattern::rows::MIN_DEGREE;
use crate::objects::pattern::Pattern;
use crate::objects::scale::NamedScale;
use crate::objects::setlist::shown::shown_octave;
use crate::objects::setlist::Setlist;
use crate::values::note::{Expression, Note, Spelling, MAX_OCTAVE, MIN_OCTAVE};
use crate::values::scale::SPELLING_OCTAVE;
use crate::values::tables::note::ROOT_NAMES;

/// The notes of a scale of seven, the fewest degrees a pattern without a scale has rows for.
pub const DIATONIC_NOTES: usize = 7;

/// A pattern as the piano roll shows it: its scale's steps in every octave, and the step each note covers from.
pub struct Roll<'a> {
    pub setlist: &'a Setlist,
    pub pattern: &'a Pattern,
    pub scale: Option<String>,
    size: i64,
    pub per_octave: i64,
    scale_steps: Vec<i64>,
    pub step_size: Rational,
    pub covering: BTreeMap<usize, usize>,
    pub default_octave: i64,
    octaves: Option<(i64, i64)>,
}

impl<'a> Roll<'a> {
    /// The pattern of a name as the piano roll shows it, in the song of a scope.
    pub fn of(scope: ReadScope<'a>, name: &str) -> Roll<'a> {
        let setlist = scope.setlist();
        let song = scope.song();
        #[expect(
            clippy::expect_used,
            reason = "a front end closes a pattern's page when its pattern is gone, and follows its renames"
        )]
        let pattern = setlist.pattern(name).expect("the editor's pattern is in the set");
        let scale = pattern_scale(setlist, song, name);
        let size = match &scale {
            Some(scale) => scale_half_steps(setlist, scale).len() as i64,
            None => notes::degree_limit(setlist, song, name).max(DIATONIC_NOTES) as i64,
        };
        let per_octave = if scale.is_some() { HALF_STEPS_PER_OCTAVE } else { size };
        let scale_steps = match &scale {
            Some(scale) => scale_half_steps(setlist, scale),
            None => (0..size).collect(),
        };
        let step_size = setlist.pattern_step_size(pattern);
        Roll {
            setlist,
            pattern,
            scale,
            size,
            per_octave,
            scale_steps,
            step_size,
            covering: covering_notes(pattern, step_size),
            default_octave: setlist.pattern_default_octave(pattern),
            octaves: pattern_octave_range(setlist, name),
        }
    }

    /// The other notes of a step's chord.
    pub fn ghost_pitches(&self, start: usize) -> BTreeSet<i64> {
        let mut ghosts = BTreeSet::new();
        if self.grabs(start) {
            return ghosts;
        }
        let scale = self
            .scale
            .as_ref()
            .and_then(|name| self.setlist.named_scale(name))
            .and_then(NamedScale::chord_scale);
        for (degree, octave, accidental) in
            chord_tones(self.pattern, start, self.step_octave(start), scale.as_ref())
        {
            let (octaves_up, place) = (
                (degree - MIN_DEGREE).div_euclid(self.size),
                (degree - MIN_DEGREE).rem_euclid(self.size),
            );
            let mut pitch =
                (octave + octaves_up) * self.per_octave + self.scale_steps[place as usize];
            if self.scale.is_some() {
                pitch += match accidental.as_deref() {
                    Some("#") => 1,
                    Some(file_format::Accidental::FLAT) => -1,
                    _ => 0,
                };
            }
            if (0..=self.highest_pitch()).contains(&pitch) {
                ghosts.insert(pitch);
            }
        }
        ghosts
    }

    pub fn is_root_moved_or_omitted(&self, start: usize) -> bool {
        if value(self.pattern, PatternRowWords::CHORD, start).is_none() {
            return false;
        }
        if value(self.pattern, PatternRowWords::INVERSION, start)
            .and_then(Data::as_whole)
            .is_some_and(|inversion| inversion != 0)
        {
            return true;
        }
        let omit = value(self.pattern, PatternRowWords::OMIT, start).and_then(Data::as_str);
        file_format::OMITTED_ROLES.iter().any(|(name, roles)| {
            Some(*name) == omit && roles.contains(&file_format::ScaleWords::ROOT)
        })
    }

    fn highest_pitch(&self) -> i64 {
        (MAX_OCTAVE + 1) * self.per_octave - 1
    }

    pub fn clamp_pitch(&self, pitch: i64) -> i64 {
        pitch.clamp(0, self.highest_pitch())
    }

    pub fn accidental_symbol(&self, step: usize) -> Option<&'a str> {
        value(self.pattern, PatternRowWords::ACCIDENTAL, step)
            .and_then(Data::as_str)
            .filter(|symbol| *symbol == "#" || *symbol == file_format::Accidental::FLAT)
    }

    fn step_octave(&self, step: usize) -> i64 {
        value(self.pattern, PatternRowWords::OCTAVE, step)
            .and_then(Data::as_whole)
            .map_or(self.default_octave, |whole| whole as i64)
    }

    pub fn grabs(&self, step: usize) -> bool {
        value(self.pattern, PatternRowWords::GRAB, step).is_some_and(Data::is_true)
    }

    pub fn pitch_of(&self, step: usize) -> Option<i64> {
        let degree =
            match value(self.pattern, PatternRowWords::DEGREE, step).and_then(Data::as_whole) {
                Some(degree) => degree as i64,
                None if self.grabs(step) => MIN_DEGREE,
                None => return None,
            };
        let (octaves_up, place) = (
            (degree - MIN_DEGREE).div_euclid(self.size),
            (degree - MIN_DEGREE).rem_euclid(self.size),
        );
        let mut pitch = (self.step_octave(step) + octaves_up) * self.per_octave
            + self.scale_steps[place as usize];
        if self.scale.is_some() {
            pitch += match self.accidental_symbol(step) {
                Some("#") => 1,
                Some(file_format::Accidental::FLAT) => -1,
                _ => 0,
            };
        }
        Some(self.clamp_pitch(pitch))
    }

    pub fn is_degree(&self, pitch: i64) -> bool {
        self.scale_steps.contains(&pitch.rem_euclid(self.per_octave))
    }

    pub fn note_at(&self, pitch: i64) -> (i64, i64, Option<&'static str>) {
        let (octave, within) =
            (pitch.div_euclid(self.per_octave), pitch.rem_euclid(self.per_octave));
        if let Some(place) = self.scale_steps.iter().position(|step| *step == within) {
            return (place as i64 + MIN_DEGREE, octave, None);
        }
        let below = self.scale_steps.iter().rposition(|step| *step < within).unwrap_or(0);
        let above = self.scale_steps.get(below + 1).copied().unwrap_or(self.per_octave);
        let flats = self
            .scale
            .as_ref()
            .is_some_and(|scale| scale_root(self.setlist, scale).ends_with(characters::FLAT_MARK));
        if within - self.scale_steps[below] == 1 && !(flats && above - within == 1) {
            return (below as i64 + MIN_DEGREE, octave, Some("#"));
        }
        let length = self.scale_steps.len();
        (
            (below + 1) as i64 % length as i64 + MIN_DEGREE,
            octave + ((below + 1) / length) as i64,
            Some(file_format::Accidental::FLAT),
        )
    }

    /// Every note of the scale in every octave, and the pitches between them that the pattern has. Highest first.
    pub fn rows(&self) -> Vec<i64> {
        let mut pitches: BTreeSet<i64> = BTreeSet::new();
        for octave in 0..=MAX_OCTAVE {
            for step in &self.scale_steps {
                pitches.insert(octave * self.per_octave + step);
            }
        }
        for start in notes::note_steps(self.pattern) {
            if let Some(pitch) = self.pitch_of(start) {
                pitches.insert(pitch);
            }
            pitches.extend(self.ghost_pitches(start));
        }
        pitches.into_iter().rev().collect()
    }

    /// The row the roll's cursor is on: the pitch it was put on, else the pattern's first note, else the default
    /// octave's first degree; held to the roll's range and snapped to a row of the rows given.
    pub fn cursor_pitch(&self, pitch: Option<i64>, rows: &[i64]) -> i64 {
        let pitch = pitch.unwrap_or_else(|| {
            notes::note_steps(self.pattern)
                .first()
                .and_then(|step| self.pitch_of(*step))
                .unwrap_or(self.default_octave * self.per_octave)
        });
        snap_to_row(self.clamp_pitch(pitch), rows)
    }

    pub fn row_label(&self, pitch: i64) -> String {
        let (degree, octave, accidental) = self.note_at(pitch);
        let shown = |octave: i64| shown_octave(self.setlist, octave).to_string();
        let label = |note: String, degree: String| {
            named(
                labels::MSG_ROLL_ROW_LABEL,
                &[(fill::NOTE, note.as_str().into()), (fill::DEGREE, degree.as_str().into())],
            )
        };
        let Some(scale) = &self.scale else {
            return label(
                named(
                    marks::MSG_ROLL_OCTAVE_ONLY,
                    &[(fill::OCTAVE, shown(octave).as_str().into())],
                ),
                degree.to_string(),
            );
        };
        let root = scale_root(self.setlist, scale);
        let Ok(at) = Note::new(Spelling { name: &root, octave }, Expression::default()) else {
            return String::new();
        };
        if accidental.is_some() {
            let (name, sounding) = at.spelled_half_step(pitch.rem_euclid(self.per_octave));
            return label(format!("{name}{}", shown(sounding)), String::new())
                .trim_end()
                .to_string();
        }
        let place = (degree - MIN_DEGREE) as usize;
        let Ok(spelling) =
            Note::new(Spelling { name: &root, octave: SPELLING_OCTAVE }, Expression::default())
        else {
            return String::new();
        };
        let sounding = octave
            + (spelling.midi_number() + self.scale_steps[place]).div_euclid(HALF_STEPS_PER_OCTAVE)
            - SPELLING_OCTAVE;
        let name =
            spelling.half_step(self.scale_steps[place]).map(|note| note.name()).unwrap_or("");
        label(format!("{name}{}", shown(sounding)), degree.to_string())
    }

    /// The labels of the rows whose labels are the widest a row of the pattern can have, which a front end measures
    /// to make room for any row's label.
    pub fn widest_row_labels(&self) -> Vec<String> {
        let octave = [MIN_OCTAVE, MAX_OCTAVE]
            .iter()
            .map(|number| shown_octave(self.setlist, *number).to_string())
            .max_by_key(|text| text.len())
            .unwrap_or_default();
        let mut notes =
            vec![named(marks::MSG_ROLL_OCTAVE_ONLY, &[(fill::OCTAVE, octave.as_str().into())])];
        notes.extend(ROOT_NAMES.iter().map(|name| format!("{name}{octave}")));
        notes
            .iter()
            .map(|note| {
                named(
                    labels::MSG_ROLL_ROW_LABEL,
                    &[
                        (fill::NOTE, note.as_str().into()),
                        (fill::DEGREE, self.size.to_string().as_str().into()),
                    ],
                )
            })
            .collect()
    }

    pub fn starts_an_octave(&self, pitch: i64) -> bool {
        pitch.rem_euclid(self.per_octave) == 0
    }

    pub fn in_range(&self, pitch: i64) -> bool {
        match self.octaves {
            None => true,
            Some((lowest, highest)) => {
                (lowest..=highest).contains(&pitch.div_euclid(self.per_octave))
            }
        }
    }

    /// Whether a step sounds and switches its instrument's keys.
    pub fn switches_keys(&self, step: usize) -> bool {
        let holds_slot = value(self.pattern, PatternRowWords::KEYSWITCH, step)
            .is_some_and(|slots| !matches!(slots, Data::List(items) if items.is_empty()));
        holds_slot && notes::has_sound(self.pattern, step)
    }
}

/// The first of the rows, highest first, at or below a pitch, else the lowest row.
fn snap_to_row(pitch: i64, rows: &[i64]) -> i64 {
    rows.iter()
        .find(|row| **row <= pitch)
        .copied()
        .or_else(|| rows.last().copied())
        .unwrap_or(pitch)
}
