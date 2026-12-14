// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What the oscillators' tests share, those of every type and those of each one: a second of a note an oscillator
//! part plays, and how often a wave crosses zero.

use llamatron_core::data::Data;

use super::*;
use crate::dsp::testing::{RATE, SECOND};

/// A note of an oscillator part from its spec, a second of it at a pitch.
pub(crate) fn played(pairs: Vec<(&str, Data)>, pitch: f64) -> Vec<f64> {
    let spec = Data::Map(pairs.into_iter().map(|(key, value)| (Data::from(key), value)).collect());
    let part = compiled(&spec, RATE);
    let mut state = OscillatorState::default();
    part.begin(&mut state, pitch);
    part.choose_band(&mut state, pitch, 0.0);
    (0..SECOND)
        .map(|place| {
            let note = SampledNote {
                pitch,
                seconds: place as f64 / RATE,
                released: None,
                moves: OscillatorModulation::default(),
                rate: RATE,
            };
            part.sample(&mut state, note).left
        })
        .collect()
}

/// How many times a second a wave crosses zero upward, which for a plain wave is its pitch's frequency.
pub(crate) fn crossings(samples: &[f64]) -> usize {
    let pair = 2;
    samples.windows(pair).filter(|pair| pair[0] < 0.0 && pair[1] >= 0.0).count()
}
