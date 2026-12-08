// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Every competing way of writing a chorus writes, on every seed, four lines of tune inside the chorus's eight bars,
//! each line holding notes and no two notes overlapping, and the same seed writes the same chorus.

use llamatron_math::mersenne_twister::{MersenneTwister, Seed};
use llamatron_music_theory::numeral::{Numeral, I, IV, V, VI};
use llamatron_music_theory::tune::TuneNote;
use llamatron_names::units::PAIR;
use llamatron_wizard::chorus_methods::lines::{LINES, LINE_TICKS};
use llamatron_wizard::chorus_methods::Method;

const SEEDS: [i128; 2] = [1, 17];
/// A chorus's chords, a bar each: two loops of I, V, vi and IV.
const CHORDS: [Numeral; 8] = [I, V, VI, IV, I, V, VI, IV];

fn written(method: Method, seed: i128) -> Vec<TuneNote> {
    method.chorus(&CHORDS, &mut MersenneTwister::new(Seed::Whole(seed)))
}

/// Over many choruses drawn from expectation, the share of leaps of a fourth or more whose next move, in the same line,
/// turns back; a line's breath before the next line is not a move.
fn share_of_leaps_turning_back(seeds: std::ops::Range<i128>) -> f64 {
    let mut turned = Vec::new();
    for seed in seeds {
        let notes = written(Method::ListenerExpectation, seed);
        turned.extend(notes.windows(PAIR + 1).filter_map(leap_turning));
    }
    let turns = turned.iter().filter(|each| **each).count();
    turns as f64 / turned.len().max(1) as f64
}

/// For three notes in one line whose first move is a leap of a fourth or more, whether the next move turns back.
fn leap_turning(three: &[TuneNote]) -> Option<bool> {
    let leap = 3;
    let [before, at, after] = three else {
        return None;
    };
    let first = at.step - before.step;
    let second = after.step - at.step;
    let in_one_line = before.start / LINE_TICKS == after.start / LINE_TICKS;
    (in_one_line && first.abs() >= leap).then_some(second != 0 && second.signum() != first.signum())
}

/// Every way of writing a chorus.
const METHODS: [Method; 5] = [
    Method::MotifAndOperations,
    Method::SkeletonThenDecoration,
    Method::ListenerExpectation,
    Method::StockFigures,
    Method::WordsFirst,
];

#[test]
fn a_chorus_drawn_from_expectation_turns_back_after_most_leaps_but_not_all() {
    let choruses = 200;
    let seeds = 1..choruses;
    let (least, most) = (0.55, 0.9);
    let share = share_of_leaps_turning_back(seeds);
    assert!(
        (least..=most).contains(&share),
        "leaps turning back: {share}"
    );
}

/// Holds that a chorus's notes do not overlap, end inside its eight bars, and fill each of its lines.
fn assert_fits(notes: &[TuneNote], label: &str) {
    for pair in notes.windows(PAIR) {
        assert!(
            pair[0].start + pair[0].length <= pair[1].start,
            "{label}: {pair:?}"
        );
    }
    let chorus_end = LINES * LINE_TICKS;
    assert!(
        notes
            .last()
            .is_some_and(|last| last.start + last.length <= chorus_end),
        "{label}"
    );
    for line in 0..LINES {
        let in_line = notes
            .iter()
            .filter(|note| note.start / LINE_TICKS == line)
            .count();
        assert!(in_line > 0, "{label}, line {line}");
    }
}

#[test]
fn every_method_writes_four_lines_inside_the_chorus_with_no_notes_overlapping() {
    for method in METHODS {
        for seed in SEEDS {
            assert_fits(&written(method, seed), &format!("{method:?}, seed {seed}"));
        }
    }
}

#[test]
fn every_method_writes_the_same_chorus_from_the_same_seed() {
    for method in METHODS {
        assert_eq!(
            written(method, SEEDS[0]),
            written(method, SEEDS[0]),
            "{method:?}"
        );
    }
}
