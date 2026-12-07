// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Every competing way of writing a chorus writes, on every seed, four lines of tune inside the chorus's eight bars,
//! each line holding notes and no two notes overlapping, and the same seed writes the same chorus.

use llamatron_math::mersenne_twister::{MersenneTwister, Seed};
use llamatron_music_theory::numeral::{Numeral, I, IV, V, VI};
use llamatron_music_theory::tune::TuneNote;
use llamatron_names::units::PAIR;
use llamatron_wizard::chorus_methods::lines::{LINES, LINE_EIGHTHS};
use llamatron_wizard::chorus_methods::{Method, METHODS};

const SEEDS: [i128; 2] = [1, 17];
/// A chorus's chords, a bar each: two loops of I, V, vi and IV.
const CHORDS: [Numeral; 8] = [I, V, VI, IV, I, V, VI, IV];

fn written(method: Method, seed: i128) -> Vec<TuneNote> {
    method.chorus(&CHORDS, &mut MersenneTwister::new(Seed::Whole(seed)))
}

/// Holds that a chorus's notes do not overlap, end inside its eight bars, and fill each of its lines.
fn assert_fits(notes: &[TuneNote], label: &str) {
    for pair in notes.windows(PAIR) {
        assert!(
            pair[0].start + pair[0].length <= pair[1].start,
            "{label}: {pair:?}"
        );
    }
    let chorus_end = LINES * LINE_EIGHTHS;
    assert!(
        notes
            .last()
            .is_some_and(|last| last.start + last.length <= chorus_end),
        "{label}"
    );
    for line in 0..LINES {
        let in_line = notes
            .iter()
            .filter(|note| note.start / LINE_EIGHTHS == line)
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
