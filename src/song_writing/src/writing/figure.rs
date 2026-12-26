// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A figure: the steps a player plays, each a stroke or a rest, written over the home chord so that a Musician moves
//! it onto each bar's chord from the `CHORDS` track; and the pattern it becomes, set step by step through the
//! pattern's own setters. A stroke may be held over the steps after it, or muted short.

use llamatron_core::data::Data;
use llamatron_core::editing::value_error::NearestValueError;
use llamatron_math::Rational;
use llamatron_model::file::constants::file_format::{Accidental, Omission, PatternRowWords};
use llamatron_model::objects::pattern::Pattern;
use llamatron_model::objects::track_type::TrackType;
use llamatron_music_theory::numeral::TRIAD_NOTES;

use crate::grid::RhythmGrid;
use crate::loudness::struck_harder;
use crate::touch::MUTED_GATE;
use crate::writing::kit::KitPiece;

/// What a step sounds: a degree of the home chord in an octave, alone, as the triad on it, as a power chord (its
/// root and fifth), or a piece of the kit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum StepSound {
    Note { degree: i64, octave: i64 },
    Chord { degree: i64, octave: i64 },
    Power { degree: i64, octave: i64 },
    Drum(KitPiece),
}

/// A sounding step: what it sounds, how hard, the steps it is held over after its own, and whether it is muted
/// short.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Stroke {
    pub(crate) sound: StepSound,
    pub(crate) velocity: i64,
    pub(crate) held: usize,
    pub(crate) muted: bool,
}

impl Stroke {
    /// A stroke one step long, not muted.
    pub(crate) fn struck(sound: StepSound, velocity: i64) -> Stroke {
        Stroke { sound, velocity, held: 0, muted: false }
    }
}

/// A player's steps, each a stroke or a rest, and the length of each step in whole notes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct StepFigure {
    pub(crate) steps: Vec<Option<Stroke>>,
    pub(crate) step_size: Rational,
}

impl StepFigure {
    /// A bar on a grid, each step made by a function of its place.
    pub(crate) fn of_steps(
        grid: RhythmGrid,
        stroke_at: impl Fn(usize) -> Option<Stroke>,
    ) -> StepFigure {
        StepFigure {
            steps: (0..grid.steps_in_a_bar()).map(stroke_at).collect(),
            step_size: grid.step_size(),
        }
    }

    /// A figure of a number of bars on a grid, every step empty.
    pub(crate) fn silent(grid: RhythmGrid, bars: usize) -> StepFigure {
        StepFigure { steps: vec![None; bars * grid.steps_in_a_bar()], step_size: grid.step_size() }
    }

    /// Whether no step of the figure sounds.
    pub(crate) fn is_silent(&self) -> bool {
        self.steps.iter().all(Option::is_none)
    }

    /// The figure with each stroke struck harder by some velocity, or softer by one under zero, as far as MIDI goes.
    pub(crate) fn louder_by(mut self, velocity: i64) -> StepFigure {
        for stroke in self.steps.iter_mut().flatten() {
            stroke.velocity = struck_harder(stroke.velocity, velocity);
        }
        self
    }

    /// The figure with a rest on one step: a cymbal giving a stroke to the crash.
    pub(crate) fn with_rest_at(&self, step: usize) -> StepFigure {
        let mut steps = self.steps.clone();
        if let Some(rested) = steps.get_mut(step) {
            *rested = None;
        }
        StepFigure { steps, step_size: self.step_size }
    }

    /// Bars on one grid played one after another, as one figure.
    pub(crate) fn joined(grid: RhythmGrid, bars: &[StepFigure]) -> StepFigure {
        let steps = bars.iter().flat_map(|bar| bar.steps.iter().copied()).collect();
        StepFigure { steps, step_size: grid.step_size() }
    }

    /// The figure as a pattern of a kind in a track's group.
    pub(crate) fn to_pattern(
        &self,
        group: &str,
        kind: TrackType,
    ) -> Result<Pattern, NearestValueError> {
        let count = self.steps.len() as i64;
        let mut pattern = Pattern::blank(count, Some(group), kind, self.step_size)?;
        for (place, stroke) in self.strokes() {
            write_stroke(&mut pattern, place, stroke)?;
        }
        Ok(pattern)
    }

    /// Each sounding step, with its place among the steps.
    fn strokes(&self) -> Vec<(usize, &Stroke)> {
        self.steps
            .iter()
            .enumerate()
            .filter_map(|(place, stroke)| stroke.as_ref().map(|stroke| (place, stroke)))
            .collect()
    }
}

/// Set one step's rows to a stroke, and tie the steps it is held over.
fn write_stroke(
    pattern: &mut Pattern,
    place: usize,
    stroke: &Stroke,
) -> Result<(), NearestValueError> {
    let mut rows: Vec<(&str, Data)> =
        vec![(PatternRowWords::VELOCITY, Data::whole(stroke.velocity))];
    rows.extend(sound_rows(stroke.sound));
    if stroke.muted {
        rows.push((PatternRowWords::GATE, Data::fraction(MUTED_GATE)));
    }
    for (row, value) in rows {
        pattern.set_value(row, place, Some(value))?;
    }
    let final_step = usize::try_from(pattern.step_count()).unwrap_or(0).saturating_sub(1);
    let last = (place + stroke.held).min(final_step);
    for tied in place + 1..=last {
        pattern.set_value(PatternRowWords::TIE, tied, Some(Data::Bool(true)))?;
    }
    Ok(())
}

/// The rows a sound sets on its step.
fn sound_rows(sound: StepSound) -> Vec<(&'static str, Data)> {
    match sound {
        StepSound::Note { degree, octave } => pitch_rows(degree, octave),
        StepSound::Chord { degree, octave } => {
            let mut rows = pitch_rows(degree, octave);
            rows.push((PatternRowWords::CHORD, Data::whole(TRIAD_NOTES)));
            rows
        }
        StepSound::Power { degree, octave } => {
            let mut rows = pitch_rows(degree, octave);
            rows.push((PatternRowWords::CHORD, Data::whole(TRIAD_NOTES)));
            rows.push((PatternRowWords::OMIT, Data::text(Omission::NO_THIRD)));
            rows
        }
        StepSound::Drum(piece) => drum_rows(piece),
    }
}

fn pitch_rows(degree: i64, octave: i64) -> Vec<(&'static str, Data)> {
    vec![
        (PatternRowWords::DEGREE, Data::whole(degree)),
        (PatternRowWords::OCTAVE, Data::whole(octave)),
    ]
}

pub(crate) fn drum_rows(piece: KitPiece) -> Vec<(&'static str, Data)> {
    let mut rows = vec![
        (PatternRowWords::DEGREE, Data::text(piece.name)),
        (PatternRowWords::OCTAVE, Data::whole(piece.octave)),
    ];
    if piece.sharp {
        rows.push((PatternRowWords::ACCIDENTAL, Data::text(Accidental::SHARP)));
    }
    rows
}
