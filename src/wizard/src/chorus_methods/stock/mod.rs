// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A writer that joins stock figures (Titon; van der Merwe): its hook is an opener and an open closer, a bar each,
//! chosen by how well they join (the rungs between them) and by their contour (an arch best, a fall next, a rise and
//! a rise never), five to nine notes with the highest heard once, each figure fitted to its chord whole. Its answer
//! is a middle figure and an open closer. New notes on a given rhythm walk the pentatonic ladder by small steps from
//! where they start. Which line is which, and how each ends, is the line plan's.

pub mod figures;
pub mod ladder;

use llamatron_math::mersenne_twister::MersenneTwister;
use llamatron_music_theory::hook_measures::longest_note;
use llamatron_music_theory::numeral::Numeral;
use llamatron_music_theory::tune::TuneNote;

use crate::chorus_methods::expectation::line::TRIES;
use crate::chorus_methods::lines::tones_at;
use crate::chorus_methods::stock::figures::{
    Figure, MIDDLES, OPENERS, OPENER_WEIGHTS, OPEN_CLOSERS,
};
use crate::chorus_methods::stock::ladder::{fitted, rung_near, step_of_rung, tones_of};
use crate::chorus_methods::writer::{NewNotes, Writer};
use crate::subgenre::TICKS_IN_A_BAR;

/// How much a join of each number of rungs weighs, from the first figure's last note to the second's first: none,
/// one, two, and three or more.
const JOIN_WEIGHTS: [f64; 4] = [3.0, 4.0, 2.0, 0.0];
/// How much a pair weighs by its contour: rising then falling, falling then falling, rising then rising, and the rest.
const ARCH_WEIGHT: f64 = 3.0;
const FALL_WEIGHT: f64 = 2.0;
const RISE_WEIGHT: f64 = 0.0;
const OTHER_CONTOUR_WEIGHT: f64 = 1.0;
/// The fewest and most notes a hook has.
const FEWEST_NOTES: usize = 5;
const MOST_NOTES: usize = 9;
/// The moves of a walk along the ladder, in rungs, drawn: mostly a rung or none.
const WALK_MOVES: [i64; 7] = [0, 1, -1, 1, -1, 2, -2];

/// The stock-figure writer.
pub struct StockWriter;

/// Two figures for a line: the first bar's and the second bar's.
struct Pair {
    first: &'static Figure,
    second: &'static Figure,
}

impl Writer for StockWriter {
    fn hook(&self, chords: &[Numeral], generator: &mut MersenneTwister) -> Vec<TuneNote> {
        line_of_pairs(hook_pair, is_hook_shaped, chords, generator)
    }

    fn answer(
        &self,
        _hook: &[TuneNote],
        chords: &[Numeral],
        generator: &mut MersenneTwister,
    ) -> Vec<TuneNote> {
        line_of_pairs(answer_pair, is_any_line, chords, generator)
    }

    fn notes_on(&self, line: &NewNotes<'_>, generator: &mut MersenneTwister) -> Vec<TuneNote> {
        let mut rung = rung_near(line.from);
        let mut notes = Vec::new();
        for (start, length) in line.rhythm {
            notes.push(TuneNote {
                start: *start,
                length: *length,
                step: step_of_rung(rung),
            });
            rung += *generator.choice(&WALK_MOVES);
        }
        notes
    }
}

/// A line of two figures from pairs drawn until one fits its chords and passes a check; after the tries, the last
/// pair that fitted.
fn line_of_pairs(
    draw: fn(&mut MersenneTwister) -> Pair,
    passes: fn(&[TuneNote], &[Numeral]) -> bool,
    chords: &[Numeral],
    generator: &mut MersenneTwister,
) -> Vec<TuneNote> {
    let mut notes = Vec::new();
    for _ in 0..TRIES {
        let Some(line) = fitted_pair(&draw(generator), chords, generator) else {
            continue;
        };
        notes = line;
        if passes(&notes, chords) {
            break;
        }
    }
    notes
}

/// A middle figure and an open closer, drawn.
fn answer_pair(generator: &mut MersenneTwister) -> Pair {
    Pair {
        first: generator.choice(&MIDDLES),
        second: generator.choice(&OPEN_CLOSERS),
    }
}

/// Every line passes: an answer needs only to fit its chords.
fn is_any_line(_notes: &[TuneNote], _chords: &[Numeral]) -> bool {
    true
}

/// An opener, by its odds, and an open closer, by its join to the opener and the pair's contour.
fn hook_pair(generator: &mut MersenneTwister) -> Pair {
    let first = &OPENERS[weighted_place(&OPENER_WEIGHTS, generator)];
    let weights: Vec<f64> = OPEN_CLOSERS
        .iter()
        .map(|second| join_weight(first, second) * contour_weight(first, second))
        .collect();
    Pair {
        first,
        second: &OPEN_CLOSERS[weighted_place(&weights, generator)],
    }
}

/// A place drawn by weight, or by even odds where no weight is above zero.
fn weighted_place(weights: &[f64], generator: &mut MersenneTwister) -> usize {
    if weights.iter().sum::<f64>() <= 0.0 {
        return generator.choice_place(weights.len());
    }
    generator.choices_places(weights.len(), Some(weights), 1)[0]
}

fn join_weight(first: &Figure, second: &Figure) -> f64 {
    let (Some(last), Some(next)) = (first.rungs.last(), second.rungs.first()) else {
        return 0.0;
    };
    let rungs = (next - last).unsigned_abs() as usize;
    JOIN_WEIGHTS[rungs.min(JOIN_WEIGHTS.len() - 1)]
}

fn contour_weight(first: &Figure, second: &Figure) -> f64 {
    match (direction(first), direction(second)) {
        (Direction::Rises, Direction::Falls) => ARCH_WEIGHT,
        (Direction::Falls, Direction::Falls) => FALL_WEIGHT,
        (Direction::Rises, Direction::Rises) => RISE_WEIGHT,
        _ => OTHER_CONTOUR_WEIGHT,
    }
}

/// Which way a figure goes from its first note to its last.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Direction {
    Rises,
    Falls,
    Holds,
}

fn direction(figure: &Figure) -> Direction {
    let (Some(first), Some(last)) = (figure.rungs.first(), figure.rungs.last()) else {
        return Direction::Holds;
    };
    match last.cmp(first) {
        std::cmp::Ordering::Greater => Direction::Rises,
        std::cmp::Ordering::Less => Direction::Falls,
        std::cmp::Ordering::Equal => Direction::Holds,
    }
}

/// A pair's figures, each fitted whole to its bar's chord; None where either cannot be.
fn fitted_pair(
    pair: &Pair,
    chords: &[Numeral],
    generator: &mut MersenneTwister,
) -> Option<Vec<TuneNote>> {
    let mut notes = fitted(pair.first, 0, &tones_of(chords.first()), generator)?;
    notes.extend(fitted(
        pair.second,
        TICKS_IN_A_BAR,
        &tones_of(chords.get(1)),
        generator,
    )?);
    Some(notes)
}

/// Whether a line has the hook's size, one peak and its long note on its chord: five to nine notes, the highest
/// heard once, the longest a tone of the chord under it (the main idea's rule, WIZ-28.25).
fn is_hook_shaped(notes: &[TuneNote], chords: &[Numeral]) -> bool {
    let highest = notes.iter().map(|note| note.step).max();
    let peaks = notes
        .iter()
        .filter(|note| Some(note.step) == highest)
        .count();
    let long_on_chord = longest_note(notes)
        .is_some_and(|longest| tones_at(chords, longest.start).contains(&longest.degree()));
    (FEWEST_NOTES..=MOST_NOTES).contains(&notes.len()) && peaks == 1 && long_on_chord
}
