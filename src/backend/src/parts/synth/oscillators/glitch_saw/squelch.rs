// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Glitch Saw's filter: four driven low-pass stages with a strong peak.

use std::f64::consts::PI;

use crate::dsp::flushed;

const STAGES: usize = 4;
/// The feedback, under the 4 at which four stages would sound on their own.
const FEEDBACK: f64 = 3.6;
const DRIVE: f64 = 2.6;
/// What the peak takes from the low end is given back.
const LOW_END: f64 = 0.35;
const LEVEL: f64 = 0.75;
const HIGHEST_SHARE: f64 = 0.4;

#[derive(Clone, Copy, Default)]
pub struct SquelchState {
    stages: [f64; STAGES],
}

impl SquelchState {
    /// `share` is the cutoff as a share of the sample rate.
    // The delay-free ladder of Zavalishin's "The Art of VA Filter Design"; our own implementation.
    #[inline]
    pub fn process(&mut self, input: f64, share: f64) -> f64 {
        let g = (PI * share.min(HIGHEST_SHARE)).tan();
        let part = g / (1.0 + g);
        let mut remembered = 0.0;
        for stage in self.stages {
            remembered = remembered * part + stage / (1.0 + g);
        }
        let whole = part.powi(STAGES as i32);
        let driven = input * DRIVE * (1.0 + FEEDBACK * LOW_END);
        let mut signal = ((driven - FEEDBACK * remembered) / (1.0 + FEEDBACK * whole)).tanh();
        for stage in self.stages.iter_mut() {
            let change = (signal - *stage) * part;
            signal = change + *stage;
            *stage = flushed(signal + change);
        }
        signal * (1.0 + FEEDBACK * LOW_END) * LEVEL
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dsp::testing::{SECOND, TENTH_SECOND};

    #[test]
    fn a_struck_filter_rings_and_dies_away_at_every_cutoff() {
        let (low, middle, high) = (0.001, 0.01, 0.1);
        for share in [low, middle, high, HIGHEST_SHARE] {
            let mut state = SquelchState::default();
            state.process(1.0, share);
            let mut loudest = 0.0_f64;
            for sample in 0..SECOND + SECOND {
                let out = state.process(0.0, share);
                if sample > SECOND {
                    loudest = loudest.max(out.abs());
                }
            }
            let silent = 1e-3;
            assert!(loudest < silent, "{share}: {loudest}");
        }
        let mut silence = SquelchState::default();
        let share = 0.01;
        assert!((0..TENTH_SECOND).all(|_| silence.process(0.0, share) == 0.0));
    }
}
