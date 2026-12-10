// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What Reverb 1's settings come to in the machine's own numbers.

use std::f64::consts::TAU;

use llamatron_core::data::Data;

use super::arithmetic::{thirty_seconds, ONE};
use super::{constants, INNER_RATE, LONGEST_PRE_DELAY};
use crate::dsp::MILLISECONDS_A_SECOND;
use crate::values::{is_on, number};

const TENTHS: f64 = 10.0;
pub(super) const MOST_DEPTH: f64 = 71.0;
const MOST_DIFFUSION: f64 = 63.0;
/// The diffusers' coefficient at the most diffusion.
const DIFFUSION_TOP: f64 = 0.75;
const SHORTEST_SECONDS: f64 = 0.1;

pub(super) struct Settings {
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

impl Settings {
    pub(super) fn compiled(spec: &Data) -> Settings {
        let of = |key: &str| number(spec, key, 0.0);
        let seconds = |key: &str| (of(key) / TENTHS).max(SHORTEST_SECONDS);
        let pre_delay = of(constants::PRE_DELAY) / MILLISECONDS_A_SECOND * INNER_RATE;
        Settings {
            bass_seconds: seconds(constants::BASS),
            mid_seconds: seconds(constants::MID),
            crossover: share_at(of(constants::CROSSOVER)),
            treble: share_at(of(constants::TREBLE_DECAY)),
            depth: (of(constants::DEPTH) / MOST_DEPTH).clamp(0.0, 1.0),
            pre_delay: (pre_delay as usize).min(LONGEST_PRE_DELAY),
            diffusion: thirty_seconds(of(constants::DIFFUSION) / MOST_DIFFUSION * DIFFUSION_TOP),
            enhances_modes: is_on(spec, constants::MODE_ENHANCE),
            follows_level: is_on(spec, constants::DECAY_OPTIMUM),
        }
    }

    /// The longest a sound takes to fall 60 dB.
    pub(super) fn longest_seconds(&self) -> f64 {
        self.bass_seconds.max(self.mid_seconds) + self.pre_delay as f64 / INNER_RATE
    }

    #[cfg(test)]
    pub(super) fn for_a_test() -> Settings {
        Settings::compiled(&Data::Null)
    }
}

/// A one-pole's thirty-seconds at a frequency.
fn share_at(hertz: f64) -> i32 {
    thirty_seconds(1.0 - (-TAU * hertz / INNER_RATE).exp()).clamp(1, ONE - 1)
}
