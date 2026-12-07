// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A chorus drawn from a listener's expectations (Narmour, *The Analysis and Cognition of Basic Melodic Structures*;
//! Huron, *Sweet Anticipation*; Temperley, "A Probabilistic Model of Melody Perception"): over a hook rhythm, each
//! note is drawn from what a listener expects next, a step most often and falling a little more than rising, a leap
//! answered by a step back the other way, the strong notes on their chords. In the hook one expectation is broken
//! once: a leap that is not answered. The lines are the hook, a line of its own, the hook again, and a closing line.

use llamatron_math::mersenne_twister::MersenneTwister;
use llamatron_music_theory::numeral::Numeral;
use llamatron_music_theory::tune::TuneNote;

use crate::chorus_methods::lines::{chorus_of, close, home_step, open, settle_strong};
use crate::main_idea::rhythm::{Row, RHYTHM_FAMILIES};

/// The moves a listener expects, in scale steps, each with how often it comes: a step down, a step up, the same
/// note, a third either way, a leap of a fourth either way.
const MOVES: [(i64, f64); 7] = [
    (-1, 0.32),
    (1, 0.24),
    (0, 0.14),
    (-2, 0.1),
    (2, 0.1),
    (-3, 0.05),
    (3, 0.05),
];
/// A leap is a move past a third, in scale steps; the step back that answers it.
const LEAP: i64 = 2;
const STEP_BACK: i64 = 1;
/// The broken expectation: a leap up of a fifth, its next move carrying on upward instead of turning back.
const SURPRISE_LEAP: i64 = 4;
const SURPRISE_CARRY: i64 = 1;
/// The degrees a line may start on.
const STARTING_DEGREES: [i64; 3] = [1, 3, 5];
/// How many notes back the last move began: the note two before the next one.
const LAST_MOVE_FROM: usize = 2;

pub fn chorus(chords: &[Numeral], generator: &mut MersenneTwister) -> Vec<TuneNote> {
    let family = *generator.choice(&RHYTHM_FAMILIES);
    let rows = family.rows(generator);
    let row = generator.choice(&rows).clone();
    let start = home_step(*generator.choice(&STARTING_DEGREES));
    let hook = drawn_line(
        &row,
        start,
        Some(generator.choice_place(row.len().max(1))),
        generator,
    );
    let mut answer = drawn_line(&row, start, None, generator);
    open(&mut answer);
    let mut closing = drawn_line(&row, start, None, generator);
    close(&mut closing);
    let mut notes = chorus_of(&[hook.clone(), answer, hook, closing]);
    settle_strong(&mut notes, chords);
    notes
}

/// A line over a row from a starting step, each move drawn as a listener expects; at the surprise's place, where
/// there is one, the leap that is not answered.
fn drawn_line(
    row: &Row,
    start: i64,
    surprise: Option<usize>,
    generator: &mut MersenneTwister,
) -> Vec<TuneNote> {
    let mut steps = vec![start];
    for place in 1..row.len() {
        let before = steps[place - 1];
        let last_move = place
            .checked_sub(LAST_MOVE_FROM)
            .map(|earlier| before - steps[earlier]);
        let surprised = surprise.is_some_and(|at| at == place || at + 1 == place);
        let step = before + expected_move(last_move, surprised, generator);
        steps.push(step);
    }
    row.iter()
        .zip(steps)
        .map(|((start, length), step)| TuneNote {
            start: *start,
            length: *length,
            step,
        })
        .collect()
}

/// The move into the next note: after a leap, a step back the other way; at a surprise, the leap or its carrying on;
/// otherwise drawn by how often a listener hears each move.
fn expected_move(last_move: Option<i64>, surprised: bool, generator: &mut MersenneTwister) -> i64 {
    if surprised {
        return if last_move == Some(SURPRISE_LEAP) {
            SURPRISE_CARRY
        } else {
            SURPRISE_LEAP
        };
    }
    if let Some(leap) = last_move.filter(|moved| moved.abs() > LEAP) {
        return -leap.signum() * STEP_BACK;
    }
    let mut left = generator.random();
    for (moved, share) in MOVES {
        if left < share {
            return moved;
        }
        left -= share;
    }
    0
}
