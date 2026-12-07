// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The pentatonic ladder, `... 5 6 1 2 3 5 6 1 2 3 ...`, and a figure fitted to its chord whole: moved by 0, then
//! one rung down, one up, two down or two up, never note by note, to a placement whose long note is not a note to
//! avoid over the chord (the home note over a chord holding the leading note, a half step under it). Among the
//! placements that pass, one whose long note is a tone of the chord weighs three times one whose long note is a
//! color.

use llamatron_math::mersenne_twister::MersenneTwister;
use llamatron_music_theory::numeral::{Numeral, DEGREES_IN_A_SCALE};
use llamatron_music_theory::tune::{degree_of, eighths, step_of, TuneNote};

use crate::chorus_methods::lines::TUNE_OCTAVE;
use crate::chorus_methods::stock::figures::Figure;

/// The major pentatonic's degrees, a rung each, from the home note.
const PENTATONIC: [i64; 5] = [1, 2, 3, 5, 6];
/// How a figure may be moved to fit its chord, in rungs, the plainest first.
const FIT_MOVES: [i64; 5] = [0, -1, 1, -2, 2];
/// A long note's degree to avoid over a chord holding the tone a half step under it.
const AVOIDED: [(i64, i64); 1] = [(1, 7)];
/// How much a placement weighs whose long note is a tone of its chord, and one whose long note is a color.
const CHORD_TONE_WEIGHT: f64 = 3.0;
const COLOR_WEIGHT: f64 = 1.0;

/// The step of a rung of the ladder, rung 0 the home note in the tune's octave.
pub fn step_of_rung(rung: i64) -> i64 {
    let rungs = PENTATONIC.len() as i64;
    let degree = PENTATONIC[rung.rem_euclid(rungs) as usize];
    step_of(degree, TUNE_OCTAVE + rung.div_euclid(rungs))
}

/// The rung whose step lies nearest a step, the lower where two are as near.
pub fn rung_near(step: i64) -> i64 {
    let rungs = PENTATONIC.len() as i64;
    let around = (step - step_of(1, TUNE_OCTAVE)) * rungs / DEGREES_IN_A_SCALE;
    (around - rungs..=around + rungs)
        .min_by_key(|rung| ((step_of_rung(*rung) - step).abs(), *rung))
        .unwrap_or(0)
}

/// A figure placed in a bar starting at a tick, moved whole to fit the chord's tones; None where no placement passes.
pub fn fitted(
    figure: &Figure,
    bar_start: usize,
    tones: &[i64],
    generator: &mut MersenneTwister,
) -> Option<Vec<TuneNote>> {
    let long_rung = *figure.rungs.get(figure.long)?;
    let passing: Vec<(i64, f64)> = FIT_MOVES
        .iter()
        .filter_map(|moved| {
            placement_weight(long_rung + moved, tones).map(|weight| (*moved, weight))
        })
        .collect();
    let weights: Vec<f64> = passing.iter().map(|(_, weight)| *weight).collect();
    if weights.is_empty() {
        return None;
    }
    let place = generator.choices_places(weights.len(), Some(&weights), 1)[0];
    let moved = passing.get(place).map_or(0, |(moved, _)| *moved);
    Some(placed(figure, bar_start, moved))
}

/// A placement's weight by its long note's rung: None where the long note is avoided over the chord.
fn placement_weight(long_rung: i64, tones: &[i64]) -> Option<f64> {
    let degree = degree_of(step_of_rung(long_rung));
    let avoided = AVOIDED
        .iter()
        .any(|(note, under)| degree == *note && tones.contains(under));
    if avoided {
        return None;
    }
    Some(if tones.contains(&degree) {
        CHORD_TONE_WEIGHT
    } else {
        COLOR_WEIGHT
    })
}

/// A figure's notes in a bar starting at a tick, moved by some rungs.
fn placed(figure: &Figure, bar_start: usize, moved: i64) -> Vec<TuneNote> {
    figure
        .rhythm
        .iter()
        .zip(figure.rungs)
        .map(|((start, length), rung)| TuneNote {
            start: bar_start + eighths(*start),
            length: eighths(*length),
            step: step_of_rung(rung + moved),
        })
        .collect()
}

/// The tones of a chord, or none where there is no chord.
pub fn tones_of(chord: Option<&Numeral>) -> Vec<i64> {
    chord.map(|chord| chord.tones_in_key()).unwrap_or_default()
}
