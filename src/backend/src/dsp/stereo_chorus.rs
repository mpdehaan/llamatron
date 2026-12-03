// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A stereo chorus: three moving copies of each channel, which move differently on the left and the right.

use std::f64::consts::TAU;

const COPIES: usize = 3;
const RATES: [f64; COPIES] = [0.55, 0.83, 0.31];
const DELAYS: [f64; COPIES] = [0.011, 0.017, 0.023];
const SWINGS: [f64; COPIES] = [0.0022, 0.0027, 0.0031];
const STARTS: [f64; COPIES] = [0.0, 0.33, 0.67];
/// How far apart the left's movement and the right's are, in cycles.
const APART: f64 = 0.27;
const LONGEST_SECONDS: f64 = 0.03;
/// How often the copies' delays are worked out, in samples.
const MOVE_SAMPLES: usize = 16;
const SETTLE: f32 = 0.77;

/// How loud each copy is.
const LIGHT_LEVEL: f32 = 0.22;
const DEEP_LEVEL: f32 = 0.45;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ChorusDepth {
    Light,
    Deep,
}

pub struct StereoChorus {
    left: Vec<f32>,
    right: Vec<f32>,
    place: usize,
    cycles: [f64; COPIES],
    left_delays: [f32; COPIES],
    right_delays: [f32; COPIES],
    until_moved: usize,
    level: f32,
    rate: f64,
}

impl StereoChorus {
    pub fn new(depth: ChorusDepth, rate: f64) -> StereoChorus {
        let length = (LONGEST_SECONDS * rate).ceil() as usize + 1;
        let level = match depth {
            ChorusDepth::Light => LIGHT_LEVEL,
            ChorusDepth::Deep => DEEP_LEVEL,
        };
        StereoChorus {
            left: vec![0.0; length],
            right: vec![0.0; length],
            place: 0,
            cycles: STARTS,
            left_delays: [0.0; COPIES],
            right_delays: [0.0; COPIES],
            until_moved: 0,
            level,
            rate,
        }
    }

    /// How long it sounds after its input ends.
    pub fn tail_samples(&self) -> usize {
        self.left.len()
    }

    pub fn reset(&mut self) {
        self.left.fill(0.0);
        self.right.fill(0.0);
    }

    pub fn process(&mut self, left: &mut [f32], right: &mut [f32]) {
        for (left, right) in left.iter_mut().zip(right.iter_mut()) {
            if self.until_moved == 0 {
                self.move_delays();
            }
            self.until_moved -= 1;
            self.place = (self.place + 1) % self.left.len();
            self.left[self.place] = *left;
            self.right[self.place] = *right;
            let left_copies = copies(&self.left, self.place, self.left_delays);
            let right_copies = copies(&self.right, self.place, self.right_delays);
            *left = (*left + left_copies * self.level) * SETTLE;
            *right = (*right + right_copies * self.level) * SETTLE;
        }
    }

    fn move_delays(&mut self) {
        self.until_moved = MOVE_SAMPLES;
        for copy in 0..COPIES {
            let cycle = self.cycles[copy] + RATES[copy] * MOVE_SAMPLES as f64 / self.rate;
            self.cycles[copy] = cycle.fract();
            self.left_delays[copy] = delay_samples(copy, cycle, self.rate);
            self.right_delays[copy] = delay_samples(copy, cycle + APART, self.rate);
        }
    }
}

fn delay_samples(copy: usize, cycle: f64, rate: f64) -> f32 {
    let seconds = DELAYS[copy] + SWINGS[copy] * (TAU * cycle).sin();
    (seconds * rate) as f32
}

/// The copies' sum, each read between two samples.
#[inline]
fn copies(line: &[f32], place: usize, delays: [f32; COPIES]) -> f32 {
    let mut sum = 0.0;
    for delay in delays {
        let whole = delay as usize;
        let share = delay - whole as f32;
        let near = line[(place + line.len() - whole) % line.len()];
        let far = line[(place + line.len() - whole - 1) % line.len()];
        sum += near + (far - near) * share;
    }
    sum
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dsp::testing::{rms, sine, RATE, TENTH_SECOND};

    #[test]
    fn a_mono_tone_comes_out_different_on_the_left_and_the_right_and_bounded() {
        let (hertz, half) = (220.0, 0.5);
        let mut chorus = StereoChorus::new(ChorusDepth::Deep, RATE);
        let mut left: Vec<f32> = (0..TENTH_SECOND)
            .map(|place| sine(hertz, half, place) as f32)
            .collect();
        let mut right = left.clone();
        chorus.process(&mut left, &mut right);
        let apart: Vec<f32> = left.iter().zip(&right).map(|(a, b)| a - b).collect();
        let least_apart = 0.01;
        assert!(rms(&apart) > least_apart);
        let loudest = 2.0;
        assert!(left.iter().all(|sample| sample.abs() < loudest));
    }
}
