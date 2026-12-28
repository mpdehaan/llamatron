// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The forces that a hand's noises put on a string, so that the string itself sounds them: a pick's edge that rubs the
//! string before it lets go, rougher over a winding; and a fingertip that rides over a winding's ridges as the hand
//! moves along the neck, a smooth push at the rate it passes them, so that its pitch rises and falls with the hand's
//! speed (the first line of the train of pushes of J. Pakarinen, T. Puputti and V. Välimäki, "Virtual slide guitar",
//! Computer Music Journal 32(3), 2008).

use std::f64::consts::PI;

use super::touches::drawn;
use crate::dsp::SQUARED;
use crate::synth::oscillators::type_move;

/// A scrape's force at full velocity and full noise, in newtons, and the share of it that the softest touch leaves.
const SCRAPE_FORCE: f64 = 0.76;
const SCRAPE_SOFTEST: f64 = 0.3;
/// A squeak's push at full noise, in newtons, where the hand moves at a speed, in meters a second.
const SQUEAK_FORCE: f64 = 0.21;
const SQUEAK_SPEED: f64 = 2.0;
/// The share of that push that moves the string while the finger presses it onto the frets: a fret's round crown is wider
/// than the valleys between the ridges, so that the string rises and falls by a small part of their depth.
const SLIDE_RUB: f64 = 0.25;
/// The ridges a second, in hertz, above which the fingertip is too soft to follow them; and the share of the sample rate
/// above which they make no sound.
const SQUEAK_CUTOFF: f64 = 6_000.0;
const HIGHEST_SQUEAK: f64 = 0.45;
/// A ridge's middle strength and how far it is from that at the most, as shares, so that no two ridges are alike.
const RIDGE_MIDDLE: f64 = 0.75;
const RIDGE_SPREAD: f64 = 0.25;

/// How loud a hand's noises are, as shares from 0 to 1: the pick's and the fretting finger's.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct HandNoises {
    pub(crate) pick: f64,
    pub(crate) finger: f64,
}

impl HandNoises {
    /// The same with what the Mod Matrix moves each by, a noise that is off staying off.
    pub(crate) fn moved_by(self, of_type: &[f64]) -> HandNoises {
        let moved = |own: f64, index: usize| {
            if own > 0.0 {
                (own + of_type[index]).clamp(0.0, 1.0)
            } else {
                0.0
            }
        };
        HandNoises {
            pick: moved(self.pick, type_move::PICK_NOISE),
            finger: moved(self.finger, type_move::FINGER_NOISE),
        }
    }
}

/// A noise of a hand: a pick's scrape, by its low-pass in hertz, the string's share of the force and how hard the note is
/// played, from 0 to 1; or a fingertip's squeak, by the winding's ridges a meter, how hard each pushes, from 0 to 1, and
/// how far the hand moves, in meters.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum HandNoise {
    Scrape { cutoff: f64, share: f64, velocity: f64 },
    Squeak { ridges: f64, sharpness: f64, meters: f64 },
}

impl HandNoise {
    /// The share of full loudness it is played at.
    fn loudness(&self, noises: &HandNoises) -> f64 {
        match self {
            HandNoise::Scrape { .. } => noises.pick,
            HandNoise::Squeak { .. } => noises.finger,
        }
    }

    /// The same as the finger makes it while it presses the string onto the frets, as in a slide.
    pub(crate) fn pressed(self) -> HandNoise {
        match self {
            HandNoise::Squeak { ridges, sharpness, meters } => {
                HandNoise::Squeak { ridges, sharpness: sharpness * SLIDE_RUB, meters }
            }
            scrape @ HandNoise::Scrape { .. } => scrape,
        }
    }
}

/// A noise as it goes on: the noise, a number of its own that its chance is drawn from, how many samples it lasts and
/// how many it has left, the states of its two low-passes, how many ridges it has passed and how strong the ridge it is on
/// is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct NoiseRun {
    noise: HandNoise,
    seed: f64,
    samples: u32,
    left: u32,
    low_pass: f64,
    low_pass_again: f64,
    passed: f64,
    ridge: f64,
}

impl NoiseRun {
    /// A noise from its start, over a number of samples, its chance drawn from a number.
    pub(crate) fn new(noise: HandNoise, samples: u32, seed: f64) -> NoiseRun {
        NoiseRun {
            noise,
            seed,
            samples,
            left: samples,
            low_pass: 0.0,
            low_pass_again: 0.0,
            passed: 0.0,
            ridge: 1.0,
        }
    }

    /// Its force on the string for the next sample, as loud as the hand's noises are, in newtons; none once it is over.
    pub(crate) fn next(&mut self, noises: &HandNoises, rate: f64) -> Option<f64> {
        Some(self.next_at_full(rate)? * self.noise.loudness(noises))
    }

    /// Its force for the next sample at full loudness.
    fn next_at_full(&mut self, rate: f64) -> Option<f64> {
        if self.left == 0 {
            return None;
        }
        let place = (self.samples - self.left) as usize;
        let along = place as f64 / f64::from(self.samples);
        self.left -= 1;
        let chance = drawn(self.seed, place);
        Some(match self.noise {
            HandNoise::Scrape { cutoff, share, velocity } => {
                let step = 1.0 - (-2.0 * PI * cutoff / rate).exp();
                self.low_pass += (chance - self.low_pass) * step;
                self.low_pass_again += (self.low_pass - self.low_pass_again) * step;
                let touch = SCRAPE_SOFTEST + (1.0 - SCRAPE_SOFTEST) * velocity;
                SCRAPE_FORCE * share * touch * along * self.low_pass_again
            }
            HandNoise::Squeak { ridges, sharpness, meters } => {
                let seconds = f64::from(self.samples) / rate;
                let speed = meters / seconds * (1.0 - (2.0 * PI * along).cos());
                let push = self.pass_ridges(ridges * speed, chance, rate);
                SQUEAK_FORCE * sharpness * speed / SQUEAK_SPEED * push
            }
        })
    }

    /// A fingertip's push for the next sample as it passes ridges, so many a second, from -1 to 1: each as strong as the
    /// chance drawn when the finger reaches it, softer the faster they pass.
    fn pass_ridges(&mut self, frequency: f64, chance: f64, rate: f64) -> f64 {
        let before = self.passed.floor();
        self.passed += frequency / rate;
        if self.passed.floor() > before {
            self.ridge = RIDGE_MIDDLE + RIDGE_SPREAD * chance;
        }
        if frequency > HIGHEST_SQUEAK * rate {
            return 0.0;
        }
        let softened = 1.0 + (frequency / SQUEAK_CUTOFF).powi(SQUARED);
        self.ridge * (2.0 * PI * self.passed).sin() / softened
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dsp::testing::RATE;

    const SAMPLES: u32 = 384;
    const SEED: f64 = 0.3;

    fn forces(noise: HandNoise) -> Vec<f64> {
        let mut run = NoiseRun::new(noise, SAMPLES, SEED);
        let loudest = HandNoises { pick: 1.0, finger: 1.0 };
        std::iter::from_fn(|| run.next(&loudest, RATE)).collect()
    }

    /// The root mean square of some forces.
    fn size(forces: &[f64]) -> f64 {
        (forces.iter().map(|force| force * force).sum::<f64>() / forces.len() as f64).sqrt()
    }

    const SCRAPE: HandNoise = HandNoise::Scrape { cutoff: 7_200.0, share: 1.0, velocity: 0.8 };

    #[test]
    fn a_scrape_starts_from_nothing_and_is_largest_as_the_pick_lets_go() {
        let forces = forces(SCRAPE);
        assert_eq!(forces.len(), SAMPLES as usize);
        assert!(forces[0].abs() < f64::EPSILON, "{}", forces[0]);
        let parts = 10;
        let tenths: Vec<f64> = forces.chunks(forces.len() / parts).map(size).collect();
        let (last, before) = tenths[..parts].split_last().expect("ten tenths");
        assert!(before.iter().all(|tenth| tenth < last), "{tenths:?}");
    }

    #[test]
    fn a_squeak_passes_every_ridge_the_hand_moves_over() {
        let (ridges, meters) = (2_763.0, 0.04);
        let squeak = HandNoise::Squeak { ridges, sharpness: 1.0, meters };
        let mut run = NoiseRun::new(squeak, SAMPLES, SEED);
        while run.next(&HandNoises::default(), RATE).is_some() {}
        assert!((run.passed - ridges * meters).abs() <= 1.0, "{} ridges", run.passed);
    }

    #[test]
    fn a_noise_repeats_from_one_number() {
        assert_eq!(forces(SCRAPE), forces(SCRAPE));
    }
}
