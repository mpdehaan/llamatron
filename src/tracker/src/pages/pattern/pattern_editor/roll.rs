// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What the piano roll knows of a pattern and its scale: the pitches it shows as rows, each row's label, and the
//! note a step plays.

use std::collections::{BTreeMap, BTreeSet};

use llamatron_math::Rational;
use llamatron_model::file::data::Data;
use llamatron_model::objects::pattern::Pattern;
use llamatron_model::objects::setlist::Setlist;
use llamatron_model::schema::tables::file_format::Row;
use llamatron_model::schema::tables::limits::{MAX_OCTAVE, MIN_DEGREE, MIN_OCTAVE};
use llamatron_model::values::note::{Expression, Note, Spelling};
use llamatron_model::values::tables::note::ROOT_NAMES;
use llamatron_names::units::HALF_STEPS_PER_OCTAVE;
use llamatron_names::{characters, file_format, fill};
use llamatron_strings::{labels, marks, named};

use super::DIATONIC_NOTES;
use crate::document::settings::shown_octave;
use crate::music::chord_text::ChordScale;
use crate::music::chord_tones::chord_tones;
use crate::music::patterns::{
    self, covering_notes, pattern_octave_range, pattern_scale, scale_half_steps, scale_root, value,
};
use crate::music::scales::SPELLING_OCTAVE;
use crate::page_core::app::App;
use crate::screen::text::cell_width;

/// What the roll needs to know of the pattern and its scale, gathered once a key or a drawing.
pub(super) struct Roll<'a> {
    pub(super) setlist: &'a Setlist,
    pub(super) pattern: &'a Pattern,
    pub(super) scale: Option<String>,
    size: i64,
    pub(super) per_octave: i64,
    scale_steps: Vec<i64>,
    pub(super) step_size: Rational,
    pub(super) covering: BTreeMap<usize, usize>,
    pub(super) default_octave: i64,
    octaves: Option<(i64, i64)>,
}

impl<'a> Roll<'a> {
    pub(super) fn of(app: &'a App, name: &str) -> Roll<'a> {
        let setlist = app.document.get_setlist();
        let song = app.document.song();
        #[expect(
            clippy::expect_used,
            reason = "the tracker closes the editor when its pattern is gone, and follows its renames"
        )]
        let pattern = setlist
            .get_pattern(name)
            .expect("the editor's pattern is in the set");
        let scale = pattern_scale(setlist, song, name);
        let size = match &scale {
            Some(scale) => scale_half_steps(setlist, scale).len() as i64,
            None => patterns::degree_limit(setlist, song, name).max(DIATONIC_NOTES) as i64,
        };
        let per_octave = if scale.is_some() {
            HALF_STEPS_PER_OCTAVE
        } else {
            size
        };
        let scale_steps = match &scale {
            Some(scale) => scale_half_steps(setlist, scale),
            None => (0..size).collect(),
        };
        let step_size = setlist.pattern_step_size(pattern);
        let default_octave = if pattern.is_drum() {
            setlist.get_default_drum_octave()
        } else {
            setlist.get_default_octave()
        };
        Roll {
            setlist,
            pattern,
            scale,
            size,
            per_octave,
            scale_steps,
            step_size,
            covering: covering_notes(pattern, step_size),
            default_octave,
            octaves: pattern_octave_range(setlist, name),
        }
    }

    /// The rows of the notes a note's chord adds above its own, for the thin lines the roll draws them as; a step that grabs
    /// has none, since its chord is built on whatever note the grab takes.
    pub(super) fn ghost_pitches(&self, start: usize) -> BTreeSet<i64> {
        let mut ghosts = BTreeSet::new();
        if self.grabs(start) {
            return ghosts;
        }
        let scale = self.scale.as_ref().and_then(|name| {
            let held = self.setlist.get_named_scale(name)?;
            ChordScale::new(&scale_root(self.setlist, name), held.get_kind().as_str()?)
        });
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

    /// Whether a note doesn't sound where it is written: its chord has an inversion, which plays the root an octave up, or
    /// its Omit row leaves the root out.
    pub(super) fn root_is_lifted(&self, start: usize) -> bool {
        if value(self.pattern, Row::CHORD, start).is_none() {
            return false;
        }
        if value(self.pattern, Row::INVERSION, start)
            .and_then(Data::as_whole)
            .is_some_and(|inversion| inversion != 0)
        {
            return true;
        }
        let omit = value(self.pattern, Row::OMIT, start).and_then(Data::as_str);
        file_format::OMITTED_ROLES.iter().any(|(name, roles)| {
            Some(*name) == omit && roles.contains(&file_format::ScaleSetting::ROOT)
        })
    }

    fn highest_pitch(&self) -> i64 {
        (MAX_OCTAVE + 1) * self.per_octave - 1
    }

    pub(super) fn clamped(&self, pitch: i64) -> i64 {
        pitch.clamp(0, self.highest_pitch())
    }

    pub(super) fn accidental_symbol(&self, step: usize) -> Option<&'a str> {
        value(self.pattern, Row::ACCIDENTAL, step)
            .and_then(Data::as_str)
            .filter(|symbol| *symbol == "#" || *symbol == file_format::Accidental::FLAT)
    }

    fn step_octave(&self, step: usize) -> i64 {
        value(self.pattern, Row::OCTAVE, step)
            .and_then(Data::as_whole)
            .map_or(self.default_octave, |whole| whole as i64)
    }

    pub(super) fn grabs(&self, step: usize) -> bool {
        value(self.pattern, Row::GRAB, step).is_some_and(Data::is_true)
    }

    pub(super) fn pitch_of(&self, step: usize) -> Option<i64> {
        let degree = match value(self.pattern, Row::DEGREE, step).and_then(Data::as_whole) {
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
        Some(self.clamped(pitch))
    }

    pub(super) fn is_degree(&self, pitch: i64) -> bool {
        self.scale_steps
            .contains(&pitch.rem_euclid(self.per_octave))
    }

    /// The degree, octave and accidental a row writes.
    pub(super) fn note_at(&self, pitch: i64) -> (i64, i64, Option<&'static str>) {
        let (octave, within) = (
            pitch.div_euclid(self.per_octave),
            pitch.rem_euclid(self.per_octave),
        );
        if let Some(place) = self.scale_steps.iter().position(|step| *step == within) {
            return (place as i64 + MIN_DEGREE, octave, None);
        }
        let below = self
            .scale_steps
            .iter()
            .rposition(|step| *step < within)
            .unwrap_or(0);
        let above = self
            .scale_steps
            .get(below + 1)
            .copied()
            .unwrap_or(self.per_octave);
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

    /// Every row the roll has, highest first: a row per degree of every octave, and a row between two degrees where a note is
    /// sharp or flat.
    pub(super) fn rows(&self) -> Vec<i64> {
        let mut pitches: BTreeSet<i64> = BTreeSet::new();
        for octave in 0..=MAX_OCTAVE {
            for step in &self.scale_steps {
                pitches.insert(octave * self.per_octave + step);
            }
        }
        for start in patterns::note_steps(self.pattern) {
            if let Some(pitch) = self.pitch_of(start) {
                pitches.insert(pitch);
            }
            pitches.extend(self.ghost_pitches(start));
        }
        pitches.into_iter().rev().collect()
    }

    pub(super) fn snapped(&self, pitch: i64, rows: &[i64]) -> i64 {
        rows.iter()
            .find(|row| **row <= pitch)
            .copied()
            .or_else(|| rows.last().copied())
            .unwrap_or(pitch)
    }

    /// The label of a pitch's row: the note's name with its octave and its degree of the scale, the octave alone where
    /// no scale is known, and the name alone for a pitch between the scale's notes.
    pub(super) fn row_label(&self, pitch: i64) -> String {
        let (degree, octave, accidental) = self.note_at(pitch);
        let shown = |octave: i64| shown_octave(self.setlist, octave).to_string();
        let label = |note: String, degree: String| {
            named(
                labels::MSG_ROLL_ROW_LABEL,
                &[
                    (fill::NOTE, note.as_str().into()),
                    (fill::DEGREE, degree.as_str().into()),
                ],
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
        let Ok(at) = Note::new(
            Spelling {
                name: &root,
                octave,
            },
            Expression::default(),
        ) else {
            return String::new();
        };
        if accidental.is_some() {
            let (name, sounding) = at.spelled_half_step(pitch.rem_euclid(self.per_octave));
            return label(format!("{name}{}", shown(sounding)), String::new())
                .trim_end()
                .to_string();
        }
        let place = (degree - MIN_DEGREE) as usize;
        let Ok(spelling) = Note::new(
            Spelling {
                name: &root,
                octave: SPELLING_OCTAVE,
            },
            Expression::default(),
        ) else {
            return String::new();
        };
        let sounding = octave
            + (spelling.get_midi_number() + self.scale_steps[place])
                .div_euclid(HALF_STEPS_PER_OCTAVE)
            - SPELLING_OCTAVE;
        let name = spelling
            .half_step(self.scale_steps[place])
            .map(|note| note.get_name())
            .unwrap_or("");
        label(format!("{name}{}", shown(sounding)), degree.to_string())
    }

    pub(super) fn widest_row_label(&self) -> usize {
        let octave = [MIN_OCTAVE, MAX_OCTAVE]
            .iter()
            .map(|number| shown_octave(self.setlist, *number).to_string())
            .max_by_key(|text| text.len())
            .unwrap_or_default();
        let mut notes = vec![named(
            marks::MSG_ROLL_OCTAVE_ONLY,
            &[(fill::OCTAVE, octave.as_str().into())],
        )];
        notes.extend(ROOT_NAMES.iter().map(|name| format!("{name}{octave}")));
        notes
            .iter()
            .map(|note| {
                let label = named(
                    labels::MSG_ROLL_ROW_LABEL,
                    &[
                        (fill::NOTE, note.as_str().into()),
                        (fill::DEGREE, self.size.to_string().as_str().into()),
                    ],
                );
                cell_width(&label)
            })
            .max()
            .unwrap_or(0)
    }

    pub(super) fn starts_an_octave(&self, pitch: i64) -> bool {
        pitch.rem_euclid(self.per_octave) == 0
    }

    pub(super) fn in_range(&self, pitch: i64) -> bool {
        match self.octaves {
            None => true,
            Some((lowest, highest)) => {
                (lowest..=highest).contains(&pitch.div_euclid(self.per_octave))
            }
        }
    }
}
