// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A figure: the steps a player plays, each a stroke or a rest, written over the home chord so that a Musician moves
//! it onto each bar's chord from the `CHORDS` track; and the pattern it becomes, set step by step through the
//! pattern's own setters. A stroke may be held over the steps after it, or muted short.

use llamatron_math::Rational;
use llamatron_model::file::data::Data;
use llamatron_model::objects::pattern::Pattern;
use llamatron_model::objects::track_kind::TrackKind;
use llamatron_model::schema::validation::InvalidValue;
use llamatron_music_theory::numeral::TRIAD_NOTES;
use llamatron_names::file_format::{Accidental, Omission, Row};

use crate::subgenre::EIGHTHS_IN_A_BAR;
use crate::touch::MUTED_GATE;
use crate::writing::kit::KitPiece;

/// What a step sounds: a degree of the home chord in an octave, alone, as the triad on it, as a power chord (its
/// root and fifth), or a piece of the kit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sound {
    Note { degree: i64, octave: i64 },
    Chord { degree: i64, octave: i64 },
    Power { degree: i64, octave: i64 },
    Drum(KitPiece),
}

/// A sounding step: what it sounds, how hard, the steps it is held over after its own, and whether it is muted
/// short.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Stroke {
    pub sound: Sound,
    pub velocity: i64,
    pub held: usize,
    pub muted: bool,
}

impl Stroke {
    /// A stroke one step long, not muted.
    pub fn struck(sound: Sound, velocity: i64) -> Stroke {
        Stroke {
            sound,
            velocity,
            held: 0,
            muted: false,
        }
    }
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

    /// A figure of a number of empty eighths.
    pub fn silent(eighths: usize) -> Figure {
        Figure {
            steps: vec![None; eighths],
            step_size: Rational::new(1, EIGHTHS_IN_A_BAR as i128),
        }
    }

    /// Whether no step of the figure sounds.
    pub fn is_silent(&self) -> bool {
        self.steps.iter().all(Option::is_none)
    }

    /// The figure with a rest on one step: a cymbal giving a stroke to the crash.
    pub fn with_rest_at(&self, step: usize) -> Figure {
        let mut steps = self.steps.clone();
        if let Some(rested) = steps.get_mut(step) {
            *rested = None;
        }
        Figure {
            steps,
            step_size: self.step_size,
        }
    }

    /// This figure, a bar, played through a section of some bars: its first bar replaced where an opening is given,
    /// its last where a fill is.
    pub fn as_section(
        &self,
        bars: usize,
        opening: Option<&Figure>,
        fill: Option<&Figure>,
    ) -> Figure {
        let mut steps: Vec<Option<Stroke>> = Vec::new();
        for bar in 0..bars {
            let last = fill.filter(|_| bar + 1 == bars);
            let first = opening.filter(|_| bar == 0);
            let played = last.or(first).unwrap_or(self);
            steps.extend(played.steps.iter().copied());
        }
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

/// Set one step's rows to a stroke, and tie the steps it is held over.
fn write_stroke(pattern: &mut Pattern, place: usize, stroke: &Stroke) -> Result<(), InvalidValue> {
    let mut rows: Vec<(&str, Data)> = vec![(Row::VELOCITY, Data::whole(stroke.velocity))];
    rows.extend(sound_rows(stroke.sound));
    if stroke.muted {
        rows.push((Row::GATE, Data::text(MUTED_GATE)));
    }
    for (row, value) in rows {
        pattern.set_value(row, place, Some(value))?;
    }
    let final_step = usize::try_from(pattern.step_count())
        .unwrap_or(0)
        .saturating_sub(1);
    let last = (place + stroke.held).min(final_step);
    for tied in place + 1..=last {
        pattern.set_value(Row::TIE, tied, Some(Data::Bool(true)))?;
    }
    Ok(())
}

/// The rows a sound sets on its step.
fn sound_rows(sound: Sound) -> Vec<(&'static str, Data)> {
    match sound {
        Sound::Note { degree, octave } => pitch_rows(degree, octave),
        Sound::Chord { degree, octave } => {
            let mut rows = pitch_rows(degree, octave);
            rows.push((Row::CHORD, Data::whole(TRIAD_NOTES)));
            rows
        }
        Sound::Power { degree, octave } => {
            let mut rows = pitch_rows(degree, octave);
            rows.push((Row::CHORD, Data::whole(TRIAD_NOTES)));
            rows.push((Row::OMIT, Data::text(Omission::NO_THIRD)));
            rows
        }
        Sound::Drum(piece) => drum_rows(piece),
    }
}

fn pitch_rows(degree: i64, octave: i64) -> Vec<(&'static str, Data)> {
    vec![
        (Row::DEGREE, Data::whole(degree)),
        (Row::OCTAVE, Data::whole(octave)),
    ]
}

fn drum_rows(piece: KitPiece) -> Vec<(&'static str, Data)> {
    let mut rows = vec![
        (Row::DEGREE, Data::text(piece.name)),
        (Row::OCTAVE, Data::whole(piece.octave)),
    ];
    if piece.sharp {
        rows.push((Row::ACCIDENTAL, Data::text(Accidental::SHARP)));
    }
    rows
}
