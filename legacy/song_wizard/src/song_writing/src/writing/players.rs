// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The melodic players' figures, on the subgenre's grid: a way of playing becomes a bar over the home chord, each hit sounding the
//! chord's root, fifth, octave, power chord or triad, held or muted as the way writes it; the last chord is struck
//! together and left to ring; and a line of notes, such as the solo, becomes the steps it plays.

use llamatron_music_theory::tune::TuneNote;

use crate::band::{Hit, HitTone, MemberStyle, PlayerRole, Way, STATES};
use crate::grid::RhythmGrid;
use crate::subgenre::TICKS_IN_A_BAR;
use crate::writing::figure::{StepFigure, StepSound, Stroke};

/// The home chord's degree, which every figure is written over, and its third, fifth, sixth and seventh.
const HOME: i64 = 1;
const THIRD: i64 = 3;
const FIFTH: i64 = 5;
const SIXTH: i64 = 6;
const SEVENTH: i64 = 7;
/// How hard the last chord is struck.
const LAST_CHORD: i64 = 104;

/// A way of playing as a bar on a grid in an octave.
pub(crate) fn way_figure(way: &Way, octave: i64, grid: RhythmGrid) -> StepFigure {
    hits_figure(way.hits, octave, grid)
}

/// Hits written in eighths as a bar on a grid in an octave, each placed on its eighth's step.
pub(crate) fn hits_figure(hits: &[Hit], octave: i64, grid: RhythmGrid) -> StepFigure {
    let mut figure = StepFigure::silent(grid, 1);
    for hit in hits {
        if let Some(step) = figure.steps.get_mut(grid.step_of_eighth(hit.at)) {
            *step = Some(hit_stroke(hit, octave, grid));
        }
    }
    figure
}

/// The stroke a hit plays, held over the steps its eighths last on the grid.
fn hit_stroke(hit: &Hit, octave: i64, grid: RhythmGrid) -> Stroke {
    Stroke {
        sound: tone_sound(hit.tone, octave),
        velocity: hit.touch.velocity(),
        held: grid.steps_of_eighths(hit.at, hit.eighths).saturating_sub(1),
        muted: hit.touch.is_muted(),
    }
}

/// What a tone sounds over the home chord in an octave.
fn tone_sound(tone: HitTone, octave: i64) -> StepSound {
    let (degree, above) = match tone {
        HitTone::Third => (THIRD, 0),
        HitTone::Fifth => (FIFTH, 0),
        HitTone::Sixth => (SIXTH, 0),
        HitTone::Seventh => (SEVENTH, 0),
        HitTone::Octave | HitTone::HighTriad => (HOME, 1),
        HitTone::Root | HitTone::Power | HitTone::Triad => (HOME, 0),
    };
    let octave = octave + above;
    match tone {
        HitTone::Root
        | HitTone::Third
        | HitTone::Fifth
        | HitTone::Sixth
        | HitTone::Seventh
        | HitTone::Octave => StepSound::Note { degree, octave },
        HitTone::Power => StepSound::Power { degree, octave },
        HitTone::Triad | HitTone::HighTriad => StepSound::Chord { degree, octave },
    }
}

/// The last chord, struck together and held through the bar: the bass on the root, every other player on the tone
/// its fullest way opens with, such as a guitar's power chord, or the triad.
pub(crate) fn last_chord(style: &MemberStyle, grid: RhythmGrid) -> StepFigure {
    let fullest = STATES.iter().rev().find_map(|state| style.way_in(*state));
    let opening = fullest.and_then(|way| way.hits.first()).map(|hit| hit.tone);
    let tone = match style.role {
        PlayerRole::Bass => HitTone::Root,
        PlayerRole::Chords
        | PlayerRole::Texture
        | PlayerRole::LeadFills
        | PlayerRole::BackingHarmony => opening.unwrap_or(HitTone::Triad),
    };
    let mut figure = StepFigure::silent(grid, 1);
    figure.steps[0] = Some(Stroke {
        sound: tone_sound(tone, style.octave),
        velocity: LAST_CHORD,
        held: grid.steps_in_a_bar() - 1,
        muted: false,
    });
    figure
}

/// How loud a line is struck: evenly, or growing from one loudness to another across it, as a solo builds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum LineLoudness {
    Even(i64),
    Rising { from: i64, to: i64 },
}

impl LineLoudness {
    /// How hard a note starting at a tick of a line some ticks long is struck.
    fn at(self, tick: usize, length: usize) -> i64 {
        match self {
            LineLoudness::Even(velocity) => velocity,
            LineLoudness::Rising { from, to } => {
                let share = tick as f64 / length.max(1) as f64;
                from + ((to - from) as f64 * share).round() as i64
            }
        }
    }
}

/// A line of notes as the steps of a number of bars on a grid, each note held through its length. A note starting
/// on neither the grid's steps nor an eighth is left out.
pub(crate) fn line_figure(
    notes: &[TuneNote],
    bars: usize,
    loudness: LineLoudness,
    grid: RhythmGrid,
) -> StepFigure {
    let mut figure = StepFigure::silent(grid, bars);
    let length = bars * TICKS_IN_A_BAR;
    for note in notes {
        let Some(start) = grid.step_of_tick(note.start) else {
            continue;
        };
        let end = grid.step_of_tick(note.end()).unwrap_or(note.end() / grid.ticks_in_a_step());
        let stroke = Stroke {
            sound: StepSound::Note { degree: note.degree(), octave: note.octave() },
            velocity: loudness.at(note.start, length),
            held: end.saturating_sub(start).saturating_sub(1),
            muted: false,
        };
        if let Some(step) = figure.steps.get_mut(start) {
            *step = Some(stroke);
        }
    }
    figure
}
