// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The melodic players' figures: a way of playing becomes a bar of eighths over the home chord, each hit sounding the
//! chord's root, fifth, octave, power chord or triad, held or muted as the way writes it; the last chord is struck
//! together and left to ring; and a line of notes, such as the solo, becomes the steps it plays.

use llamatron_music_theory::tune::{TuneNote, TICKS_IN_AN_EIGHTH};

use crate::band::{Hit, Job, PlayerStyle, Tone, Way};
use crate::subgenre::EIGHTHS_IN_A_BAR;
use crate::writing::figure::{Figure, Sound, Stroke};

/// The home chord's degree, which every figure is written over, and its third, fifth, sixth and seventh.
const HOME: i64 = 1;
const THIRD: i64 = 3;
const FIFTH: i64 = 5;
const SIXTH: i64 = 6;
const SEVENTH: i64 = 7;
/// How hard the last chord is struck.
const LAST_CHORD: i64 = 104;

/// A way of playing as a bar of eighths in an octave.
pub fn way_figure(way: &Way, octave: i64) -> Figure {
    hits_figure(way.hits, octave)
}

/// Hits as a bar of eighths in an octave.
pub fn hits_figure(hits: &[Hit], octave: i64) -> Figure {
    let mut figure = Figure::silent(EIGHTHS_IN_A_BAR);
    for hit in hits {
        if let Some(step) = figure.steps.get_mut(hit.at) {
            *step = Some(hit_stroke(hit, octave));
        }
    }
    figure
}

/// The stroke a hit plays.
fn hit_stroke(hit: &Hit, octave: i64) -> Stroke {
    Stroke {
        sound: tone_sound(hit.tone, octave),
        velocity: hit.touch.velocity(),
        held: hit.eighths.saturating_sub(1),
        muted: hit.touch.is_muted(),
    }
}

/// What a tone sounds over the home chord in an octave.
fn tone_sound(tone: Tone, octave: i64) -> Sound {
    let (degree, above) = match tone {
        Tone::Third => (THIRD, 0),
        Tone::Fifth => (FIFTH, 0),
        Tone::Sixth => (SIXTH, 0),
        Tone::Seventh => (SEVENTH, 0),
        Tone::Octave | Tone::HighTriad => (HOME, 1),
        Tone::Root | Tone::Power | Tone::Triad => (HOME, 0),
    };
    let octave = octave + above;
    match tone {
        Tone::Root | Tone::Third | Tone::Fifth | Tone::Sixth | Tone::Seventh | Tone::Octave => {
            Sound::Note { degree, octave }
        }
        Tone::Power => Sound::Power { degree, octave },
        Tone::Triad | Tone::HighTriad => Sound::Chord { degree, octave },
    }
}

/// The last chord, struck together and held through the bar: the bass on the root, every other player on the tone
/// its fullest way opens with, such as a guitar's power chord, or the triad.
pub fn last_chord(style: &PlayerStyle) -> Figure {
    let fullest = style.ways.iter().rev().flatten().next();
    let opening = fullest.and_then(|way| way.hits.first()).map(|hit| hit.tone);
    let tone = match style.job {
        Job::Bass => Tone::Root,
        Job::Chords | Job::Color | Job::Lead | Job::Voices => opening.unwrap_or(Tone::Triad),
    };
    let mut figure = Figure::silent(EIGHTHS_IN_A_BAR);
    figure.steps[0] = Some(Stroke {
        sound: tone_sound(tone, style.octave),
        velocity: LAST_CHORD,
        held: EIGHTHS_IN_A_BAR - 1,
        muted: false,
    });
    figure
}

/// A line of notes as the eighths of a number of bars, each note held through its length. A player's figure is a
/// grid of eighths, so a note starting between eighths is left out.
pub fn line_figure(notes: &[TuneNote], bars: usize, velocity: i64) -> Figure {
    let mut figure = Figure::silent(bars * EIGHTHS_IN_A_BAR);
    for note in notes {
        if !note.start.is_multiple_of(TICKS_IN_AN_EIGHTH) {
            continue;
        }
        let stroke = Stroke {
            sound: Sound::Note {
                degree: note.degree(),
                octave: note.octave(),
            },
            velocity,
            held: (note.length / TICKS_IN_AN_EIGHTH).saturating_sub(1),
            muted: false,
        };
        if let Some(step) = figure.steps.get_mut(note.start / TICKS_IN_AN_EIGHTH) {
            *step = Some(stroke);
        }
    }
    figure
}
