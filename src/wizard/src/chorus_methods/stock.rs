// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A chorus joined from stock figures (Titon, *Early Downhome Blues*; van der Merwe, *Origins of the Popular Style*):
//! short pentatonic formulas of a bar, the kind singers of blues, soul and rock reuse, two of them joined into the
//! hook. The lines are the hook, the hook again over the next chords, an answer of two other figures ending open, and
//! a closing line whose second bar falls 3-2-1 home.

use llamatron_math::mersenne_twister::MersenneTwister;
use llamatron_music_theory::numeral::Numeral;
use llamatron_music_theory::tune::{eighths, TuneNote};

use crate::chorus_methods::lines::{chorus_of, home_step, open, settle_strong};
use crate::subgenre::TICKS_IN_A_BAR;

/// A figure of a bar: each note's start and length in eighths, and its degree of the scale, the major pentatonic's
/// 1, 2, 3, 5 and 6.
struct Figure {
    rhythm: &'static [(usize, usize)],
    degrees: &'static [i64],
}

const FIGURES: [Figure; 6] = [
    Figure {
        rhythm: &[(0, 2), (2, 2), (4, 4)],
        degrees: &[5, 6, 5],
    },
    Figure {
        rhythm: &[(0, 1), (1, 1), (2, 2), (4, 4)],
        degrees: &[1, 2, 3, 5],
    },
    Figure {
        rhythm: &[(1, 1), (2, 2), (4, 2), (6, 2)],
        degrees: &[6, 5, 3, 2],
    },
    Figure {
        rhythm: &[(0, 4), (4, 4)],
        degrees: &[5, 3],
    },
    Figure {
        rhythm: &[(0, 2), (2, 1), (3, 5)],
        degrees: &[3, 3, 5],
    },
    Figure {
        rhythm: &[(1, 1), (2, 1), (3, 1), (4, 4)],
        degrees: &[1, 6, 1, 2],
    },
];
/// The fall home that closes the chorus.
const FALL_HOME: Figure = Figure {
    rhythm: &[(0, 2), (2, 2), (4, 4)],
    degrees: &[3, 2, 1],
};

pub fn chorus(chords: &[Numeral], generator: &mut MersenneTwister) -> Vec<TuneNote> {
    let hook = joined(drawn(generator), drawn(generator));
    let mut answer = joined(drawn(generator), drawn(generator));
    open(&mut answer);
    let closing = joined(drawn(generator), &FALL_HOME);
    let mut notes = chorus_of(&[hook.clone(), hook, answer, closing]);
    settle_strong(&mut notes, chords);
    notes
}

fn drawn(generator: &mut MersenneTwister) -> &'static Figure {
    &FIGURES[generator.choice_place(FIGURES.len())]
}

/// Two figures, the second in the line's second bar.
fn joined(first: &Figure, second: &Figure) -> Vec<TuneNote> {
    let mut notes = notes_of(first, 0);
    notes.extend(notes_of(second, TICKS_IN_A_BAR));
    notes
}

/// A figure's notes in a bar starting at a tick.
fn notes_of(figure: &Figure, bar_start: usize) -> Vec<TuneNote> {
    figure
        .rhythm
        .iter()
        .zip(figure.degrees)
        .map(|((start, length), degree)| TuneNote {
            start: bar_start + eighths(*start),
            length: eighths(*length),
            step: home_step(*degree),
        })
        .collect()
}
