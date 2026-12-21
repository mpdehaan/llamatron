// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What the oscillators' tests share, those of every type and those of each one: a second of a note an oscillator
//! part plays, or several keys held together, its shared source worked out a span at a time where it has one, and how
//! often a wave crosses zero, and its period.

use llamatron_core::data::Data;

use super::*;
use crate::dsp::testing::{RATE, SECOND};

/// A note of an oscillator part from its spec, a second of it at a pitch.
pub(crate) fn played(pairs: Vec<(&str, Data)>, pitch: f64) -> Vec<f64> {
    played_keys(pairs, &[pitch], 0.0).swap_remove(0)
}

/// Keys of an oscillator part from its spec held together, a second of each alone, its shared source bent by some
/// semitones where it has one.
pub(crate) fn played_keys(pairs: Vec<(&str, Data)>, pitches: &[f64], bend: f64) -> Vec<Vec<f64>> {
    let spec = Data::Map(pairs.into_iter().map(|(key, value)| (Data::from(key), value)).collect());
    let mut part = compiled(&spec, RATE);
    let mut states: Vec<OscillatorState> = pitches
        .iter()
        .map(|pitch| {
            let mut state = OscillatorState::default();
            part.begin(&mut state, *pitch, None);
            part.choose_band(&mut state, *pitch, 0.0);
            state
        })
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

/// How many times a second a wave crosses zero upward, which for a plain wave is its pitch's frequency.
pub(crate) fn crossings(samples: &[f64]) -> usize {
    let pair = 2;
    samples.windows(pair).filter(|pair| pair[0] < 0.0 && pair[1] >= 0.0).count()
}

/// The period of a wave in samples, by its cumulative mean normalized difference over a window from half a second in:
/// the shortest lag at which the wave nearly repeats, taken at the bottom of its dip, so that a wave of many harmonics
/// is measured by its fundamental.
pub(crate) fn period(samples: &[f64]) -> usize {
    let (window, longest, repeats) = (4096, 2048, 0.15);
    let from = SECOND / 2;
    let difference = |lag: usize| -> f64 {
        (from..from + window)
            .map(|place| {
                let apart = samples[place] - samples[place + lag];
                apart * apart
            })
            .sum()
    };
    let mut running = 0.0;
    let mut lag = 1;
    while lag < longest {
        let here = difference(lag);
        running += here;
        if here * lag as f64 / running < repeats {
            while lag + 1 < longest && difference(lag + 1) < difference(lag) {
                lag += 1;
            }
            return lag;
        }
        lag += 1;
    }
    longest
}
