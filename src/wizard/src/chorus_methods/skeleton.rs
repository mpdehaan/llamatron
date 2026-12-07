// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A chorus from a skeleton, then decoration (the voice-leading tradition: Forte, *The American Popular Ballad of the
//! Golden Era*; Everett, *The Foundations of Rock*): each line is first a slow line of structural notes on beats 1 and
//! 3, stepping down from a chosen degree and placed on a tone of the chord under it, then decorated between them
//! with a passing note, a neighbor note, or nothing. The lines end open, closed, open and closed, as a period does,
//! and the third line starts higher.

use llamatron_math::mersenne_twister::MersenneTwister;
use llamatron_music_theory::numeral::Numeral;
use llamatron_music_theory::tune::TuneNote;

use crate::chorus_methods::lines::{
    chorus_of, end, home_step, line_chords, tones_at, LINES, LINE_EIGHTHS, PERIOD_ENDINGS,
    STRONG_BEAT_EIGHTHS,
};
use crate::main_idea::shape::nearest_tone;

/// The degrees a line's skeleton may start from: the fifth, the third, or the home note an octave up.
const STARTING_DEGREES: [i64; 3] = [5, 3, 8];
/// How much higher the third line's skeleton starts, in scale steps.
const LIFT: i64 = 2;
/// The structural notes of a line, one on each strong beat.
const STRUCTURAL_NOTES: usize = LINE_EIGHTHS / STRONG_BEAT_EIGHTHS;
/// A decorating note falls halfway between two structural notes, in eighths.
const HALFWAY: usize = STRONG_BEAT_EIGHTHS / 2;

/// What stands between two structural notes.
#[derive(Clone, Copy)]
enum Decoration {
    /// A note on the way to the next structural note.
    Passing,
    /// The note a step above, returning.
    Neighbor,
    /// Nothing: the structural note held.
    Held,
}

const DECORATIONS: [Decoration; 3] = [Decoration::Passing, Decoration::Neighbor, Decoration::Held];

pub fn chorus(chords: &[Numeral], generator: &mut MersenneTwister) -> Vec<TuneNote> {
    let start = home_step(*generator.choice(&STARTING_DEGREES));
    let starts = [start, start, start + LIFT, start];
    let mut lines: [Vec<TuneNote>; LINES] =
        std::array::from_fn(|place| line(starts[place], line_chords(chords, place), generator));
    for (line, ending) in lines.iter_mut().zip(PERIOD_ENDINGS) {
        end(line, ending);
    }
    chorus_of(&lines)
}

/// A line: its skeleton stepping down from a step, each structural note on its chord, then decorated.
fn line(from: i64, chords: &[Numeral], generator: &mut MersenneTwister) -> Vec<TuneNote> {
    let skeleton: Vec<i64> = (0..STRUCTURAL_NOTES)
        .map(|place| {
            nearest_tone(
                from - place as i64,
                &tones_at(chords, place * STRONG_BEAT_EIGHTHS),
            )
        })
        .collect();
    let mut notes = Vec::new();
    for (place, step) in skeleton.iter().enumerate() {
        let next = skeleton.get(place + 1).copied();
        let decoration = next.map(|_| *generator.choice(&DECORATIONS));
        notes.extend(decorated(
            place * STRONG_BEAT_EIGHTHS,
            *step,
            next,
            decoration,
        ));
    }
    notes
}

/// A structural note at a time and what follows it before the next structural note.
fn decorated(
    at: usize,
    step: i64,
    next: Option<i64>,
    decoration: Option<Decoration>,
) -> Vec<TuneNote> {
    let held = TuneNote {
        start: at,
        length: STRONG_BEAT_EIGHTHS,
        step,
    };
    let (Some(next), Some(decoration)) = (next, decoration) else {
        return vec![held];
    };
    let between = match decoration {
        Decoration::Passing => (step + next) / 2,
        Decoration::Neighbor => step + 1,
        Decoration::Held => return vec![held],
    };
    vec![
        TuneNote {
            start: at,
            length: HALFWAY,
            step,
        },
        TuneNote {
            start: at + HALFWAY,
            length: HALFWAY,
            step: between,
        },
    ]
}
