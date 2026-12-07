// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Where notes start against the beat and the bar: the place in the beat each onset falls on, a bar's sixteenth
//! places, and the syncopation of a row of onsets.

use std::collections::BTreeSet;

use llamatron_importers::reading::PartNote;
use llamatron_math::rational::Rational;

/// Where in the beat a note starts: on it, on its half, on a swung half, on a quarter, on a third, or elsewhere.
pub(crate) const ONSET_PLACES: usize = 6;
const ON_BEAT: usize = 0;
const ON_EIGHTH: usize = 1;
const ON_SWUNG_EIGHTH: usize = 2;
const ON_SIXTEENTH: usize = 3;
const ON_TRIPLET: usize = 4;
const OFF_GRID: usize = 5;
const HALVES: i128 = 2;
const QUARTERS: i128 = 4;
const THIRDS: i128 = 3;
/// The last third of a beat, where a swung eighth falls, counted with the swung eighths and not with the triplets.
const SWUNG_THIRD: i128 = 2;
/// The latest a swung eighth falls, in quarters of the beat.
const LATEST_SWING_QUARTERS: i128 = 3;
/// The sixteenths of a bar of four, the only bar the syncopation is measured in.
pub(crate) const SIXTEENTHS: usize = 16;
/// The metrical weight of each sixteenth of a bar of four, the bar's start strongest (Longuet-Higgins and Lee).
const WEIGHTS: [i64; SIXTEENTHS] = [
    0, -4, -3, -4, -2, -4, -3, -4, -1, -4, -3, -4, -2, -4, -3, -4,
];

/// Where in its beat a time falls.
pub(crate) fn onset_place(time: Rational, beat: Rational) -> usize {
    let counted = time / beat;
    let within = counted - Rational::whole(counted.floor());
    if within == Rational::ZERO {
        ON_BEAT
    } else if (within * Rational::whole(HALVES)).is_whole() {
        ON_EIGHTH
    } else if (within * Rational::whole(QUARTERS)).is_whole() {
        ON_SIXTEENTH
    } else if (within * Rational::whole(THIRDS)).is_whole()
        && within != Rational::new(SWUNG_THIRD, THIRDS)
    {
        ON_TRIPLET
    } else if is_swung(within) {
        ON_SWUNG_EIGHTH
    } else {
        OFF_GRID
    }
}

/// A late eighth: after the beat's half and before its last quarter, the third of a triplet counted swung.
fn is_swung(within: Rational) -> bool {
    within > Rational::new(1, HALVES) && within < Rational::new(LATEST_SWING_QUARTERS, QUARTERS)
}

pub(crate) fn is_swung_place(place: usize) -> bool {
    place == ON_SWUNG_EIGHTH
}

pub(crate) fn is_offbeat_eighth(place: usize) -> bool {
    place == ON_EIGHTH || place == ON_SWUNG_EIGHTH
}

pub(crate) fn is_triplet_place(place: usize) -> bool {
    place == ON_TRIPLET
}

/// The sixteenth of the bar a time starts on, counted from a start, when it falls on one.
pub(crate) fn sixteenth_of(time: Rational, start: Rational, bar: Rational) -> Option<usize> {
    let in_bar = (time - start) / bar;
    let place = (in_bar - Rational::whole(in_bar.floor())) * Rational::whole(SIXTEENTHS as i128);
    place.is_whole().then_some(place.floor() as usize)
}

/// The sixteenths of the bar, folded over every bar, that some notes start on.
pub(crate) fn onset_row(notes: &[PartNote], start: Rational, bar: Rational) -> BTreeSet<usize> {
    notes
        .iter()
        .filter_map(|note| sixteenth_of(note.start, start, bar))
        .collect()
}

/// The syncopation of each bar's onsets, averaged over the bars that have onsets: a note on a weak sixteenth whose
/// next stronger sixteenth holds no onset scores the difference of their weights. None outside a bar of four.
pub(crate) fn syncopation(
    notes: &[PartNote],
    start: Rational,
    bar: Rational,
    bars: usize,
) -> Option<f64> {
    if bar != Rational::whole(1) || bars == 0 {
        return None;
    }
    let mut rows = vec![[false; SIXTEENTHS]; bars];
    for note in notes {
        let place = ((note.start - start) / bar).floor() as usize;
        if let (Some(row), Some(sixteenth)) =
            (rows.get_mut(place), sixteenth_of(note.start, start, bar))
        {
            row[sixteenth] = true;
        }
    }
    let played: Vec<&[bool; SIXTEENTHS]> = rows.iter().filter(|row| row.contains(&true)).collect();
    if played.is_empty() {
        return Some(0.0);
    }
    Some(played.iter().map(|row| row_syncopation(row)).sum::<i64>() as f64 / played.len() as f64)
}

fn row_syncopation(row: &[bool; SIXTEENTHS]) -> i64 {
    (0..SIXTEENTHS)
        .filter(|place| row[*place])
        .map(|place| onset_syncopation(row, place))
        .sum()
}

/// What one onset adds: the weight of the next stronger sixteenth before the next onset, less its own, when that
/// sixteenth is silent.
fn onset_syncopation(row: &[bool; SIXTEENTHS], place: usize) -> i64 {
    let later = (place + 1..SIXTEENTHS).take_while(|next| !row[*next]);
    later
        .filter(|next| WEIGHTS[*next] > WEIGHTS[place])
        .map(|next| WEIGHTS[next] - WEIGHTS[place])
        .next()
        .unwrap_or(0)
}
