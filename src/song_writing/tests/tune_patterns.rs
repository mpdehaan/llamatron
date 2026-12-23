// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A section's tune is written as a pattern at the coarsest step that holds its notes: a tune of eighths in eighths, so
//! that it stays easy to edit, a tune with a sixteenth in sixteenths, and a tune with a triplet eighth in triplets.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_math::Rational;
use llamatron_model::objects::pattern::STEP_SIZE;
use llamatron_music_theory::tune::{
    eighths, TuneNote, TICKS_IN_AN_EIGHTH, TICKS_IN_A_SIXTEENTH, TICKS_IN_A_TRIPLET_EIGHTH,
};
use llamatron_song_writing::subgenre::TICKS_IN_A_BAR;
use llamatron_song_writing::writing::tune::tune_pattern;

const STEP: i64 = 30;
const QUARTER: usize = eighths(2);

/// A one-bar chorus whose tune is a note on the bar's first tick and a second note starting some ticks in, held to
/// the bar's end.
fn one_bar_with_second_note_at(ticks: usize) -> Vec<TuneNote> {
    vec![
        TuneNote { start: 0, length: ticks, step: STEP },
        TuneNote { start: ticks, length: TICKS_IN_A_BAR - ticks, step: STEP + 1 },
    ]
}

/// The step size and the step count of the pattern a tune of one bar is written as, where it writes.
fn step_of_pattern(tune: &[TuneNote]) -> Option<(Option<Rational>, i128)> {
    let pattern = tune_pattern(tune, 1).ok()?;
    Some((pattern.own(&STEP_SIZE), pattern.step_count()))
}

#[test]
fn a_tune_is_written_at_the_coarsest_step_that_holds_its_notes() {
    let cases = [
        (QUARTER, TICKS_IN_AN_EIGHTH),
        (TICKS_IN_A_SIXTEENTH, TICKS_IN_A_SIXTEENTH),
        (TICKS_IN_A_TRIPLET_EIGHTH, TICKS_IN_A_TRIPLET_EIGHTH),
    ];
    for (second_note_at, step_ticks) in cases {
        let written = step_of_pattern(&one_bar_with_second_note_at(second_note_at));
        let expected_size = Rational::new(step_ticks as i128, TICKS_IN_A_BAR as i128);
        let expected_steps = (TICKS_IN_A_BAR / step_ticks) as i128;
        assert_eq!(
            written,
            Some((Some(expected_size), expected_steps)),
            "second note at {second_note_at}"
        );
    }
}
