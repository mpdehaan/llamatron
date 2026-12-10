// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What Reverb 1's settings come to in the machine's own numbers.

use std::f64::consts::TAU;

use super::arithmetic::{thirty_seconds, ONE};
use super::settings::Reverb1Effect;
use super::{INNER_RATE, LONGEST_PRE_DELAY};
use crate::dsp::MILLISECONDS_A_SECOND;

const TENTHS: f64 = 10.0;
pub(super) const MOST_DEPTH: f64 = 71.0;
const MOST_DIFFUSION: f64 = 63.0;
/// The diffusers' coefficient at the most diffusion.
const DIFFUSION_TOP: f64 = 0.75;
const SHORTEST_SECONDS: f64 = 0.1;

pub(super) struct MachineSettings {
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

impl MachineSettings {
    /// What its object's settings come to in the machine's own numbers.
    pub(super) fn of(effect: &Reverb1Effect) -> MachineSettings {
        let seconds = |tenths: i64| (tenths as f64 / TENTHS).max(SHORTEST_SECONDS);
        let pre_delay = effect.pre_delay() as f64 / MILLISECONDS_A_SECOND * INNER_RATE;
        MachineSettings {
            bass_seconds: seconds(effect.bass()),
            mid_seconds: seconds(effect.mid()),
            crossover: share_at(effect.crossover() as f64),
            treble: share_at(effect.treble_decay() as f64),
            depth: (effect.depth() as f64 / MOST_DEPTH).clamp(0.0, 1.0),
            pre_delay: (pre_delay as usize).min(LONGEST_PRE_DELAY),
            diffusion: thirty_seconds(effect.diffusion() as f64 / MOST_DIFFUSION * DIFFUSION_TOP),
            enhances_modes: effect.mode_enhance(),
            follows_level: effect.decay_optimum(),
        }
    }

    /// The longest a sound takes to fall 60 dB.
    pub(super) fn longest_seconds(&self) -> f64 {
        self.bass_seconds.max(self.mid_seconds) + self.pre_delay as f64 / INNER_RATE
    }

    /// Every setting at its least, as a test of the machine alone takes them.
    #[cfg(test)]
    pub(super) fn for_a_test() -> MachineSettings {
        MachineSettings {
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
