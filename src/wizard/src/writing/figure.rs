// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A figure: the steps a player plays, each a note or a rest, written over the home chord so that a Musician moves
//! it onto each bar's chord from the `CHORDS` track; and the pattern it becomes, set step by step through the
//! pattern's own setters.

use llamatron_math::Rational;
use llamatron_model::file::data::Data;
use llamatron_model::objects::pattern::Pattern;
use llamatron_model::objects::track_kind::TrackKind;
use llamatron_model::schema::validation::InvalidValue;
use llamatron_music_theory::numeral::TRIAD_NOTES;
use llamatron_names::file_format::{Accidental, Row};

use crate::subgenre::EIGHTHS_IN_A_BAR;
use crate::writing::kit::KitPiece;

/// What a step sounds: a degree of the home chord in an octave, alone or as the chord on it, or a piece of the kit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sound {
    Note { degree: i64, octave: i64 },
    Chord { degree: i64, octave: i64 },
    Drum(KitPiece),
}

/// A sounding step: what it sounds and how hard.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Stroke {
    pub sound: Sound,
    pub velocity: i64,
}

/// A player's steps, each a stroke or a rest, and the length of each step in whole notes.
pub struct Figure {
    pub steps: Vec<Option<Stroke>>,
    pub step_size: Rational,
}

impl Figure {
    /// A bar of eighths, each step made by a function of its place.
    pub fn of_eighths(stroke_at: impl Fn(usize) -> Option<Stroke>) -> Figure {
        Figure {
            steps: (0..EIGHTHS_IN_A_BAR).map(stroke_at).collect(),
            step_size: Rational::new(1, EIGHTHS_IN_A_BAR as i128),
        }
    }

    /// This figure played a number of times, then another of the same step, once: a groove that ends in a fill.
    pub fn ending_in(&self, times: usize, last: &Figure) -> Figure {
        let mut steps: Vec<Option<Stroke>> = Vec::new();
        for _ in 0..times {
            steps.extend(self.steps.iter().copied());
        }
        steps.extend(last.steps.iter().copied());
        Figure {
            steps,
            step_size: self.step_size,
        }
    }

    /// The figure as a pattern of a kind in a track's group.
    pub fn to_pattern(&self, group: &str, kind: TrackKind) -> Result<Pattern, String> {
        let count = self.steps.len() as i64;
        let mut pattern = Pattern::blank(count, Some(group), kind, self.step_size)
            .map_err(|problem| problem.message)?;
        for (place, stroke) in self.strokes() {
            write_stroke(&mut pattern, place, stroke).map_err(|problem| problem.message)?;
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

/// Set one step's rows to a stroke.
fn write_stroke(pattern: &mut Pattern, place: usize, stroke: &Stroke) -> Result<(), InvalidValue> {
    let mut rows: Vec<(&str, Data)> = vec![(Row::VELOCITY, Data::whole(stroke.velocity))];
    match stroke.sound {
        Sound::Note { degree, octave } => {
            rows.push((Row::DEGREE, Data::whole(degree)));
            rows.push((Row::OCTAVE, Data::whole(octave)));
        }
        Sound::Chord { degree, octave } => {
            rows.push((Row::DEGREE, Data::whole(degree)));
            rows.push((Row::OCTAVE, Data::whole(octave)));
            rows.push((Row::CHORD, Data::whole(TRIAD_NOTES)));
        }
        Sound::Drum(piece) => {
            rows.push((Row::DEGREE, Data::text(piece.name)));
            rows.push((Row::OCTAVE, Data::whole(piece.octave)));
            if piece.sharp {
                rows.push((Row::ACCIDENTAL, Data::text(Accidental::SHARP)));
            }
        }
    }
    for (row, value) in rows {
        pattern.set_value(row, place, Some(value))?;
    }
    Ok(())
}
