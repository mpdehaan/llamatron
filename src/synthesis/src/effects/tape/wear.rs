// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Old tape: a top that has dulled, a level that wavers, and moments when the tape leaves the head.

use std::f64::consts::TAU;

use crate::dsp::smoother::{GlidingValue, SETTLED};
use crate::dsp::{flushed, Random};

const NEW_HERTZ: f64 = 22_000.0;
/// How many octaves the top falls by at the most wear.
const WEAR_OCTAVES: f64 = 2.8;
const MOST_WAVER: f64 = 0.35;
/// How often the waver turns, and how smoothly.
const WAVER_SECONDS: f64 = 0.28;
const WAVER_SMOOTHING_SECONDS: f64 = 0.16;
const MOST_DROPOUTS_A_SECOND: f64 = 1.5;
const SHORTEST_DROPOUT: f64 = 0.04;
const LONGEST_DROPOUT: f64 = 0.24;
const SHALLOWEST: f64 = 0.45;
/// What a whole dropout takes from the level, and the octaves it takes from the top.
const DROPOUT_LEVEL: f64 = 0.7;
const DROPOUT_OCTAVES: f64 = 4.0;
const SEED: u64 = 2_711;
const DROPOUT_SEED: u64 = 3_119;
const SEED_STEP: u64 = 7_907;
const CONTROL_SAMPLES: usize = 16;

pub(super) struct Wear {
    /// How worn the tape is, from 0 to 1, gliding from where an edit found it.
    amount: GlidingValue,
    /// The share of control steps that a dropout begins at.
    chance: f64,
    /// The wavering's draws, the track's own, and the dropouts', the tape's.
    random: Random,
    dropout_random: Random,
    waver: f64,
    waver_target: f64,
    until_waver: f64,
    dropout: Dropout,
    top: f64,
    top_share: f64,
    gain: f64,
    gain_step: f64,
    until_worked_out: usize,
    rate: f64,
}

/// A moment when the tape leaves the head, if one is under way.
#[derive(Clone, Copy, Default)]
struct Dropout {
    seconds: f64,
    length: f64,
    depth: f64,
}

impl Dropout {
    /// How far off the head the tape is, from 0 to its depth.
    fn lift(&self) -> f64 {
        if self.seconds >= self.length {
            return 0.0;
        }
        let turn = self.seconds / self.length;
        self.depth * (1.0 - (TAU * turn).cos()) / 2.0
    }
}

impl Wear {
    pub(super) fn new(amount: f64, dropouts: f64, rate: f64) -> Wear {
        let step = CONTROL_SAMPLES as f64 / rate;
        Wear {
            amount: GlidingValue::new(amount),
            chance: dropouts * MOST_DROPOUTS_A_SECOND * step,
            random: Random::new(SEED),
            dropout_random: Random::new(DROPOUT_SEED),
            waver: 0.0,
            waver_target: 0.0,
            until_waver: 0.0,
            dropout: Dropout::default(),
            top: 0.0,
            top_share: 1.0,
            gain: 1.0,
            gain_step: 0.0,
            until_worked_out: 0,
            rate,
        }
    }

    /// The wavering is each track's own, seeded by its side; the dropouts are the tape's, which both tracks share.
    pub(super) fn seed(&mut self, number: u64, side: u64) {
        self.random = Random::new(SEED + number * SEED_STEP + side);
        self.dropout_random = Random::new(DROPOUT_SEED + number * SEED_STEP);
    }

    pub(super) fn reset(&mut self) {
        self.top = 0.0;
        self.dropout = Dropout::default();
    }

    /// Go on from the wear an edit replaces: its low pass's state, a dropout under way, the waver and the gain where
    /// they stood and were going, and the dropouts' draws, the tape's own.
    pub(super) fn carry(&mut self, from: &Wear) {
        self.top = from.top;
        self.dropout = from.dropout;
        (self.waver, self.waver_target, self.until_waver) =
            (from.waver, from.waver_target, from.until_waver);
        (self.gain, self.gain_step, self.until_worked_out) =
            (from.gain, from.gain_step, from.until_worked_out);
        self.dropout_random = from.dropout_random.clone();
    }

    /// Go on from the wavering's draws of the wear an edit replaces on the same track.
    pub(super) fn carry_waver_draws(&mut self, from: &Wear) {
        self.random = from.random.clone();
    }

    /// Glide its amount from where the wear an edit replaces stood, with as much of the edit's move left as given.
    pub(super) fn glide_from(&mut self, from: &Wear, left: f64) {
        self.amount.glide_from(from.amount, left);
    }

    /// One sample through the wear, with an edit's move left as given. New tape passes the sound as it comes, its low
    /// pass standing on it, so that wear an edit brings in starts from the sound as it was.
    #[inline]
    pub(super) fn process(&mut self, input: f64, edit_left: f64) -> f64 {
        let amount = self.amount.value(edit_left);
        if edit_left == SETTLED && amount == 0.0 && self.chance == 0.0 {
            self.top = input;
            return input;
        }
        if self.until_worked_out == 0 {
            self.until_worked_out = CONTROL_SAMPLES;
            self.work_out(amount);
        }
        self.until_worked_out -= 1;
        self.gain += self.gain_step;
        self.top = flushed(self.top + (input - self.top) * self.top_share);
        self.top * self.gain
    }

    /// The low pass and the gain for the next control step, at an amount of wear.
    fn work_out(&mut self, amount: f64) {
        let step = CONTROL_SAMPLES as f64 / self.rate;
        self.waver_on(step);
        self.drop_out(step);
        let lift = self.dropout.lift();
        let octaves = WEAR_OCTAVES * amount + DROPOUT_OCTAVES * lift;
        let hertz = NEW_HERTZ * (-octaves).exp2();
        self.top_share = 1.0 - (-TAU * hertz / self.rate).exp();
        let wavered = 1.0 - MOST_WAVER * amount * self.waver;
        let target = wavered * (1.0 - DROPOUT_LEVEL * lift);
        self.gain_step = (target - self.gain) / CONTROL_SAMPLES as f64;
    }

    fn waver_on(&mut self, step: f64) {
        self.until_waver -= step;
        if self.until_waver <= 0.0 {
            self.until_waver = WAVER_SECONDS;
            self.waver_target = self.random.uniform();
        }
        let share = 1.0 - (-step / WAVER_SMOOTHING_SECONDS).exp();
        self.waver += (self.waver_target - self.waver) * share;
    }

    fn drop_out(&mut self, step: f64) {
        self.dropout.seconds += step;
        if self.dropout.seconds < self.dropout.length {
            return;
        }
        if self.dropout_random.uniform() < self.chance {
            self.dropout = Dropout {
                seconds: 0.0,
                length: self.dropout_random.between(SHORTEST_DROPOUT, LONGEST_DROPOUT),
                depth: self.dropout_random.between(SHALLOWEST, 1.0),
            };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dsp::testing::{decibels, rms, sine, RATE, SECOND};

    fn played(wear: f64, dropouts: f64, hertz: f64, seconds: usize) -> Vec<f32> {
        let mut worn = Wear::new(wear, dropouts, RATE);
        let at = |place: usize| worn.process(sine(hertz, 1.0, place), SETTLED) as f32;
        (0..seconds * SECOND).map(at).collect()
    }

    #[test]
    fn new_tape_changes_nothing_and_worn_tape_loses_its_top() {
        let (hertz, half) = (9_000.0, 0.5);
        let new = played(0.0, 0.0, hertz, 1);
        let plain: Vec<f32> = (0..SECOND).map(|place| sine(hertz, 1.0, place) as f32).collect();
        assert_eq!(new, plain);
        let lost = decibels(rms(&new) / rms(&played(half, 0.0, hertz, 1)));
        let least = 2.5;
        assert!(lost > least, "{lost:.1} dB");
    }

    #[test]
    fn dropouts_dip_the_level_now_and_then() {
        let (hertz, seconds, piece) = (400.0, 20, 1_200);
        let out = played(0.0, 1.0, hertz, seconds);
        let levels: Vec<f64> = out.chunks_exact(piece).map(rms).collect();
        let usual = std::f64::consts::FRAC_1_SQRT_2;
        let dip = 0.8;
        let dipped = levels.iter().filter(|level| **level < usual * dip).count();
        let (fewest, most) = (5, 200);
        assert!((fewest..most).contains(&dipped), "{dipped}");
    }
}
