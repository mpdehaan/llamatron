// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What Reverb 1's settings come to in the machine's own numbers.

use std::f64::consts::TAU;

use llamatron_core::editing::described::HasSettings;

use super::arithmetic::{thirty_seconds, ONE};
use super::settings::Reverb1Effect;
use super::{
    BASS, CROSSOVER, DECAY_OPTIMUM, DEPTH, DIFFUSION, INNER_RATE, LONGEST_PRE_DELAY, MID,
    MODE_ENHANCE, PRE_DELAY, TREBLE_DECAY,
};
use crate::dsp::MILLISECONDS_A_SECOND;

const TENTHS: f64 = 10.0;
pub(super) const MOST_DEPTH: f64 = 71.0;
const MOST_DIFFUSION: f64 = 63.0;
/// The diffusers' coefficient at the most diffusion.
const DIFFUSION_TOP: f64 = 0.75;
const SHORTEST_SECONDS: f64 = 0.1;

pub(super) struct Reverb1Values {
    pub(super) bass_seconds: f64,
    pub(super) mid_seconds: f64,
    pub(super) crossover: i32,
    pub(super) treble: i32,
    /// From near, 0, to far, 1.
    pub(super) depth: f64,
    /// In samples.
    pub(super) pre_delay: usize,
    pub(super) diffusion: i32,
    pub(super) enhances_modes: bool,
    pub(super) follows_level: bool,
}

impl Reverb1Values {
    /// What its object's settings come to in the machine's own numbers.
    pub(super) fn of(effect: &Reverb1Effect) -> Reverb1Values {
        let seconds = |tenths: i64| (tenths as f64 / TENTHS).max(SHORTEST_SECONDS);
        let pre_delay = effect.get(&PRE_DELAY) as f64 / MILLISECONDS_A_SECOND * INNER_RATE;
        Reverb1Values {
            bass_seconds: seconds(effect.get(&BASS)),
            mid_seconds: seconds(effect.get(&MID)),
            crossover: share_at(effect.get(&CROSSOVER) as f64),
            treble: share_at(effect.get(&TREBLE_DECAY) as f64),
            depth: (effect.get(&DEPTH) as f64 / MOST_DEPTH).clamp(0.0, 1.0),
            pre_delay: (pre_delay as usize).min(LONGEST_PRE_DELAY),
            diffusion: thirty_seconds(
                effect.get(&DIFFUSION) as f64 / MOST_DIFFUSION * DIFFUSION_TOP,
            ),
            enhances_modes: effect.get(&MODE_ENHANCE),
            follows_level: effect.get(&DECAY_OPTIMUM),
        }
    }

    /// The longest a sound takes to fall 60 dB.
    pub(super) fn longest_seconds(&self) -> f64 {
        self.bass_seconds.max(self.mid_seconds) + self.pre_delay as f64 / INNER_RATE
    }

    /// Every setting at its least, as a test of the machine alone takes them.
    #[cfg(test)]
    #[cfg(test)]
    pub(super) fn for_a_test() -> Reverb1Values {
        Reverb1Values {
            bass_seconds: SHORTEST_SECONDS,
            mid_seconds: SHORTEST_SECONDS,
            crossover: share_at(0.0),
            treble: share_at(0.0),
            depth: 0.0,
            pre_delay: 0,
            diffusion: thirty_seconds(0.0),
            enhances_modes: false,
            follows_level: false,
        }
    }
}

/// A one-pole's thirty-seconds at a frequency.
fn share_at(hertz: f64) -> i32 {
    thirty_seconds(1.0 - (-TAU * hertz / INNER_RATE).exp()).clamp(1, ONE - 1)
}
