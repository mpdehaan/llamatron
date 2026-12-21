// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What the oscillators' tests share, those of every type and those of each one: a second of a note an oscillator
//! part plays, or several keys held together, each key started as an instrument starts its notes, its shared source
//! worked out a span at a time where it has one, and how often a wave crosses zero, and its period.

use llamatron_core::data::Data;

use super::*;
use crate::dsp::testing::{RATE, SECOND};
use crate::dsp::Random;

/// A note of an oscillator part from its spec, a second of it at a pitch.
pub(crate) fn played(pairs: Vec<(&str, Data)>, pitch: f64) -> Vec<f64> {
    played_keys(pairs, &[pitch], 0.0).swap_remove(0)
}

/// The seed an instrument's oscillators' parts are drawn from, and the seed of the random numbers its notes draw.
const INSTRUMENT_SEED: u64 = 7;
const NOTES_SEED: u64 = 11;

/// Keys of an oscillator part from its spec held together, a second of each alone, its shared source bent by some
/// semitones where it has one.
pub(crate) fn played_keys(pairs: Vec<(&str, Data)>, pitches: &[f64], bend: f64) -> Vec<Vec<f64>> {
    let spec = Data::Map(pairs.into_iter().map(|(key, value)| (Data::from(key), value)).collect());
    let mut part = compiled(&spec, RATE);
    part.seed_unit(INSTRUMENT_SEED);
    let mut random = Random::new(NOTES_SEED);
    let mut states: Vec<OscillatorState> = pitches
        .iter()
        .enumerate()
        .map(|(place, pitch)| start_key(&part, *pitch, &mut random, place))
        .collect();
    let mut heard = vec![Vec::with_capacity(SECOND); pitches.len()];
    for place in 0..SECOND {
        let at = place % source::SOURCE_SPAN;
        if at == 0 {
            let first = place as i64;
            let span = source::SourceSpan { at, first, count: source::SOURCE_SPAN, bend };
            part.run_source(span, pitches.iter().copied());
        }
        for ((state, pitch), samples) in states.iter_mut().zip(pitches).zip(&mut heard) {
            let note = SampledNote {
                pitch: *pitch,
                seconds: place as f64 / RATE,
                released: None,
                moves: OscillatorModulation::default(),
                rate: RATE,
                at,
                edit_left: crate::dsp::smoother::SETTLED,
            };
            samples.push(part.sample(state, note).left);
        }
    }
    heard
}

/// The state of a key's note started as an instrument starts one, the key pressed at a place among those held: begun
/// at its pitch, its free-running oscillators set going at phases drawn from the note's random number, told whether
/// other keys were held, and its table's band chosen.
fn start_key(
    part: &CompiledOscillators,
    pitch: f64,
    random: &mut Random,
    place: usize,
) -> OscillatorState {
    let mut state = OscillatorState::default();
    part.begin(&mut state, pitch, None);
    part.free_run(&mut state, random.between(-1.0, 1.0), 0.0);
    part.begin_among(&mut state, keys_down(place));
    part.choose_band(&mut state, pitch, 0.0);
    state
}

/// Whether the other keys were all up as a key goes down: the first key pressed finds them up, every later one held.
fn keys_down(place: usize) -> organ::KeysDown {
    if place == 0 {
        organ::KeysDown::AllUp
    } else {
        organ::KeysDown::OthersHeld
    }
}

/// How many times a second a wave crosses zero upward, which for a plain wave is its pitch's frequency.
pub(crate) fn crossings(samples: &[f64]) -> usize {
    let pair = 2;
    samples.windows(pair).filter(|pair| pair[0] < 0.0 && pair[1] >= 0.0).count()
}

/// The period of a wave in samples, by its cumulative mean normalized difference over a window from half a second in:
/// the shortest lag at which the wave nearly repeats, taken at the bottom of its dip, so that a wave of many harmonics
/// is measured by its fundamental. Lags step by a quarter of a sample, the wave read between its samples on a straight
/// line, so that a sharp wave whose period falls between two samples, as a key divided from a shared source's does, is
/// still found to repeat there.
pub(crate) fn period(samples: &[f64]) -> f64 {
    let (window, longest, repeats, step) = (4096, 2048.0, 0.15, 0.25);
    let from = SECOND / 2;
    let difference = |lag: f64| -> f64 {
        (from..from + window)
            .map(|place| {
                let apart = samples[place] - between_samples(samples, place as f64 + lag);
                apart * apart
            })
            .sum()
    };
    let mut running = 0.0;
    let mut lags = 0.0;
    let mut lag = step;
    while lag < longest {
        let here = difference(lag);
        running += here;
        lags += 1.0;
        if here * lags / running < repeats {
            while lag + step < longest && difference(lag + step) < difference(lag) {
                lag += step;
            }
            return lag;
        }
        lag += step;
    }
    longest
}

/// A wave read at a place between two of its samples, on the straight line between them.
fn between_samples(samples: &[f64], place: f64) -> f64 {
    let before = place.floor();
    let at = before as usize;
    samples[at] + (place - before) * (samples[at + 1] - samples[at])
}
