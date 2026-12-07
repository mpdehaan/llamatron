// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What makes a short figure easy to remember and sing back, each as a measure from 0 to 1 (HOOKS, "What Makes a Hook
//! Good"; WIZ-28.25): short notes running into a long one, one leap recovered by a step back, the peak heard once on a
//! stress, a plain contour, a compact range of few pitches, the strong beats holding the longer notes, and the long
//! note on the third or fifth of its chord. The bands are starting values, to be corrected by listening.

use llamatron_names::units::PAIR;

use crate::tune::{eighths, TuneNote};

/// A leap is a move past a fourth: more than three scale steps.
const LEAP_STEPS: i64 = 3;
/// A step back that recovers a leap is no larger than a third.
const RECOVERY_STEPS: i64 = 2;
/// The long note is three times the typical note or more for the full measure, twice for half of it.
const LONG_AGAINST_TYPICAL: usize = 3;
const LONGER_AGAINST_TYPICAL: usize = 2;
/// The turns of direction a plain contour has at most, and the most that still counts half.
const MOST_TURNS_PLAIN: usize = 1;
const MOST_TURNS_FOR_HALF: usize = 2;
/// The figure is split in thirds to find its last third.
const THIRDS: usize = 3;
/// The ticks of a beat, and of the half bar whose start is a strong beat.
const TICKS_IN_A_BEAT: usize = eighths(2);
const TICKS_IN_A_STRONG_BEAT: usize = eighths(4);
/// The widest and narrowest compact span, in scale steps: a third to a sixth.
const NARROWEST_SPAN: i64 = 2;
const WIDEST_SPAN: i64 = 5;
/// The fewest and most different pitches of a figure that is easily sung.
const FEWEST_PITCHES: usize = 3;
const MOST_PITCHES: usize = 4;
const FULL: f64 = 1.0;
const HALF: f64 = 0.5;
const NONE: f64 = 0.0;

/// Short notes running into a long one: the longest note three times the typical one or more, reaching into the last
/// third of the figure.
pub fn short_into_long(notes: &[TuneNote]) -> f64 {
    let Some(longest) = longest_note(notes) else {
        return NONE;
    };
    let typical = typical_length(notes);
    let span = notes.last().map_or(0, |last| last.end());
    let in_last_third = longest.end() * THIRDS > span * (THIRDS - 1);
    if longest.length >= typical * LONG_AGAINST_TYPICAL && in_last_third {
        return FULL;
    }
    if longest.length >= typical * LONGER_AGAINST_TYPICAL {
        return HALF;
    }
    NONE
}

/// One leap, recovered by a step the other way; no leap at all is plain, and more than one is hard to sing.
pub fn recovered_leap(notes: &[TuneNote]) -> f64 {
    let moves = moves_of(notes);
    let leaps: Vec<usize> = (0..moves.len())
        .filter(|place| moves[*place].abs() > LEAP_STEPS)
        .collect();
    match leaps.as_slice() {
        [] => HALF,
        [place] => match moves.get(place + 1) {
            Some(back)
                if back.signum() == -moves[*place].signum() && back.abs() <= RECOVERY_STEPS =>
            {
                FULL
            }
            _ => NONE,
        },
        _ => NONE,
    }
}

/// The highest note heard once, on a beat.
pub fn single_peak_on_stress(notes: &[TuneNote]) -> f64 {
    let Some(highest) = notes.iter().map(|note| note.step).max() else {
        return NONE;
    };
    let peaks: Vec<&TuneNote> = notes.iter().filter(|note| note.step == highest).collect();
    match peaks.as_slice() {
        [peak] if peak.start.is_multiple_of(TICKS_IN_A_BEAT) => FULL,
        [_] => HALF,
        _ => NONE,
    }
}

/// A plain contour: one turn of direction or none.
pub fn plain_contour(notes: &[TuneNote]) -> f64 {
    let directions: Vec<i64> = moves_of(notes)
        .into_iter()
        .map(i64::signum)
        .filter(|way| *way != 0)
        .collect();
    let turns = directions
        .windows(PAIR)
        .filter(|pair| pair[0] != pair[1])
        .count();
    match turns {
        0..=MOST_TURNS_PLAIN => FULL,
        MOST_TURNS_FOR_HALF => HALF,
        _ => NONE,
    }
}

/// A compact range of few pitches: a third to a sixth, three or four different notes.
pub fn compact_range(notes: &[TuneNote]) -> f64 {
    let mut pitches: Vec<i64> = notes.iter().map(|note| note.step).collect();
    pitches.sort_unstable();
    pitches.dedup();
    let Some(lowest) = pitches.first() else {
        return NONE;
    };
    let highest = pitches.last().unwrap_or(lowest);
    let spans = (NARROWEST_SPAN..=WIDEST_SPAN).contains(&(highest - lowest));
    let few = (FEWEST_PITCHES..=MOST_PITCHES).contains(&pitches.len());
    match (spans, few) {
        (true, true) => FULL,
        (true, false) | (false, true) => HALF,
        (false, false) => NONE,
    }
}

/// The strong beats holding the longer notes: the notes on beats 1 and 3 last longer, on average, than the rest.
pub fn stresses_agree(notes: &[TuneNote]) -> f64 {
    let (strong, weak): (Vec<&TuneNote>, Vec<&TuneNote>) = notes
        .iter()
        .partition(|note| note.start.is_multiple_of(TICKS_IN_A_STRONG_BEAT));
    if strong.is_empty() {
        return NONE;
    }
    if weak.is_empty() || average_length(&strong) >= average_length(&weak) {
        return FULL;
    }
    NONE
}

/// The long note on the third or fifth of its chord, given the chord's tones in the key, root first; on the root it
/// is settled rather than hanging, half as good.
pub fn long_note_on_chord(notes: &[TuneNote], tones: &[i64]) -> f64 {
    let Some(longest) = longest_note(notes) else {
        return NONE;
    };
    match tones.iter().position(|tone| *tone == longest.degree()) {
        Some(0) => HALF,
        Some(_) => FULL,
        None => NONE,
    }
}

/// The longest note, the last of equals.
pub fn longest_note(notes: &[TuneNote]) -> Option<TuneNote> {
    notes.iter().copied().rev().max_by_key(|note| note.length)
}

/// Each move from one note to the next, in scale steps.
fn moves_of(notes: &[TuneNote]) -> Vec<i64> {
    notes
        .windows(PAIR)
        .map(|pair| pair[1].step - pair[0].step)
        .collect()
}

/// The typical note's length: the middle length, the shorter of the two middle ones where the count is even.
fn typical_length(notes: &[TuneNote]) -> usize {
    let mut lengths: Vec<usize> = notes.iter().map(|note| note.length).collect();
    lengths.sort_unstable();
    let middle = lengths.len().saturating_sub(1) / 2;
    lengths.get(middle).copied().unwrap_or(1)
}

fn average_length(notes: &[&TuneNote]) -> f64 {
    let total: usize = notes.iter().map(|note| note.length).sum();
    total as f64 / notes.len() as f64
}
