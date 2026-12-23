// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What the oscillators' tests share, those of every type and those of each one: a second of a note an oscillator
//! part plays, or several keys held together, and how often a wave crosses zero, and its period.

use llamatron_core::data::Data;

use super::compiled;
use super::key_run::KeyRun;
use crate::dsp::testing::{RATE, SECOND};

/// A note of an oscillator part from its spec, a second of it at a pitch.
pub(crate) fn played(pairs: Vec<(&str, Data)>, pitch: f64) -> Vec<f64> {
    played_keys(pairs, &[pitch], 0.0).swap_remove(0)
}

/// Keys of an oscillator part from its spec held together, a second of each alone, its shared source bent by some
/// semitones where it has one.
pub(crate) fn played_keys(pairs: Vec<(&str, Data)>, pitches: &[f64], bend: f64) -> Vec<Vec<f64>> {
    let spec = Data::Map(pairs.into_iter().map(|(key, value)| (Data::from(key), value)).collect());
    let mut run = KeyRun::new(compiled(&spec, RATE), pitches, bend, RATE);
    let mut heard = vec![Vec::with_capacity(SECOND); pitches.len()];
    for _ in 0..SECOND {
        for (samples, sample) in heard.iter_mut().zip(run.next_samples()) {
            samples.push(sample.left);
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
