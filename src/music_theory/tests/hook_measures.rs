// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The measures of a hook, each held on figures written out note by note: a figure of short notes into a long one, a
//! leap recovered and two leaps, a peak heard once or twice, a plain and a zigzag contour, a compact and a sprawling
//! range, and a long note on its chord's third, root or a note outside it.

use llamatron_music_theory::hook_measures::{
    compact_range, long_note_on_chord, plain_contour, recovered_leap, short_into_long,
    single_peak_on_stress, stresses_agree,
};
use llamatron_music_theory::numeral::I;
use llamatron_music_theory::tune::{eighths, step_of, TuneNote};

const OCTAVE: i64 = 4;
const FULL: f64 = 1.0;
const HALF: f64 = 0.5;
const NONE: f64 = 0.0;

/// A figure's notes, each its start and length in eighths and its degree in the octave.
type Figure = &'static [(usize, usize, i64)];

/// Three eighths rising through the home chord to a long fifth on beat 3: the plainest hook.
const RISING_TO_A_LONG_FIFTH: Figure = &[(0, 1, 1), (1, 1, 2), (2, 2, 3), (4, 4, 5)];
const EVEN_QUARTERS: Figure = &[(0, 2, 1), (2, 2, 2), (4, 2, 3), (6, 2, 4)];
const LEAP_RECOVERED: Figure = &[(0, 2, 1), (2, 2, 6), (4, 4, 5)];
const TWO_LEAPS: Figure = &[(0, 2, 1), (2, 2, 6), (4, 4, 1)];
const PEAK_TWICE: Figure = &[(0, 2, 5), (2, 2, 3), (4, 4, 5)];
const ZIGZAG: Figure = &[(0, 1, 1), (1, 1, 3), (2, 1, 2), (3, 1, 4), (4, 4, 3)];
const SPRAWL: Figure = &[(0, 1, 1), (1, 1, 7), (2, 1, 2), (3, 1, 6), (4, 4, 4)];
const LONG_OFF_THE_BEAT: Figure = &[(0, 1, 1), (1, 3, 3), (4, 1, 5), (5, 3, 3)];
const LONG_ROOT: Figure = &[(0, 1, 3), (1, 1, 2), (2, 6, 1)];
const LONG_OUTSIDER: Figure = &[(0, 1, 3), (1, 1, 2), (2, 6, 4)];

/// A figure's notes in the octave.
#[cfg(test)]
fn notes_of(figure: Figure) -> Vec<TuneNote> {
    figure
        .iter()
        .map(|(start, length, degree)| TuneNote {
            start: eighths(*start),
            length: eighths(*length),
            step: step_of(*degree, OCTAVE),
        })
        .collect()
}

#[test]
fn short_notes_into_a_long_one_score_full_and_even_notes_none() {
    assert_eq!(short_into_long(&notes_of(RISING_TO_A_LONG_FIFTH)), FULL);
    assert_eq!(short_into_long(&notes_of(EVEN_QUARTERS)), NONE);
}

#[test]
fn one_leap_recovered_scores_full_two_leaps_none_and_steps_half() {
    assert_eq!(recovered_leap(&notes_of(LEAP_RECOVERED)), FULL);
    assert_eq!(recovered_leap(&notes_of(TWO_LEAPS)), NONE);
    assert_eq!(recovered_leap(&notes_of(RISING_TO_A_LONG_FIFTH)), HALF);
}

#[test]
fn a_peak_heard_once_on_a_beat_scores_full_and_twice_none() {
    assert_eq!(
        single_peak_on_stress(&notes_of(RISING_TO_A_LONG_FIFTH)),
        FULL
    );
    assert_eq!(single_peak_on_stress(&notes_of(PEAK_TWICE)), NONE);
}

#[test]
fn a_plain_contour_scores_full_and_a_zigzag_none() {
    assert_eq!(plain_contour(&notes_of(RISING_TO_A_LONG_FIFTH)), FULL);
    assert_eq!(plain_contour(&notes_of(ZIGZAG)), NONE);
}

#[test]
fn a_compact_range_of_few_pitches_scores_full_and_a_sprawl_none() {
    assert_eq!(compact_range(&notes_of(RISING_TO_A_LONG_FIFTH)), FULL);
    assert_eq!(compact_range(&notes_of(SPRAWL)), NONE);
}

#[test]
fn the_long_note_on_a_beat_agrees_with_the_stresses() {
    assert_eq!(stresses_agree(&notes_of(RISING_TO_A_LONG_FIFTH)), FULL);
    assert_eq!(stresses_agree(&notes_of(LONG_OFF_THE_BEAT)), NONE);
}

#[test]
fn a_long_fifth_scores_full_a_long_root_half_and_a_long_outsider_none() {
    let tones = I.tones_in_key();
    let fifth = notes_of(RISING_TO_A_LONG_FIFTH);
    assert_eq!(long_note_on_chord(&fifth, &tones), FULL);
    assert_eq!(long_note_on_chord(&notes_of(LONG_ROOT), &tones), HALF);
    assert_eq!(long_note_on_chord(&notes_of(LONG_OUTSIDER), &tones), NONE);
}
