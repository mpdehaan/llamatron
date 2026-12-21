// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A seeded value that wanders smoothly from -1 to 1: a new target drawn every cycle of its rate, reached from the last
//! along a half cosine, so that it never jumps and never stops at a fixed shape (EFFECTS_RESEARCH.md, 7.3).

use std::f64::consts::PI;

use super::{Random, HALF};

pub(crate) struct Wander {
    random: Random,
    from: f64,
    to: f64,
    /// How far it is from the last target to the next, from 0 to 1, and how far one sample takes it.
    along: f64,
    step: f64,
}

impl Wander {
    /// A wander from a seed, a new target every cycle of a rate in hertz, at a sample rate.
    pub(crate) fn new(seed: u64, hertz: f64, rate: f64) -> Wander {
        let mut random = Random::new(seed);
        let from = random.between(-1.0, 1.0);
        let to = random.between(-1.0, 1.0);
        let along = random.uniform();
        Wander { random, from, to, along, step: hertz / rate }
    }

    /// Go on from where the wander an edit replaces stands and the draws it would make, at this one's own rate.
    pub(crate) fn carry(&mut self, from: &Wander) {
        self.random = from.random.clone();
        (self.from, self.to, self.along) = (from.from, from.to, from.along);
    }

    /// Where it stands, from -1 to 1.
    pub(crate) fn value(&self) -> f64 {
        let eased = HALF - HALF * (PI * self.along).cos();
        self.from + (self.to - self.from) * eased
    }

    /// Move on by a number of samples, each a share of a sample's step, as a wander slowed or stopped does.
    pub(crate) fn advance(&mut self, samples: f64) {
        self.along += self.step * samples;
        while self.along >= 1.0 {
            self.along -= 1.0;
            self.from = self.to;
            self.to = self.random.between(-1.0, 1.0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dsp::testing::{RATE, SECOND};

    /// It stays between -1 and 1, moves by no more than its half cosine allows in a sample, and is the same from one
    /// seed every time.
    #[test]
    fn it_wanders_smoothly_within_its_bounds_and_repeats_from_its_seed() {
        let (seed, hertz) = (7, 2.0);
        let (mut first, mut second) =
            (Wander::new(seed, hertz, RATE), Wander::new(seed, hertz, RATE));
        let mut last = first.value();
        let most_step = PI * hertz / RATE;
        for _ in 0..SECOND {
            first.advance(1.0);
            second.advance(1.0);
            let value = first.value();
            assert!(value.abs() <= 1.0);
            assert!((value - last).abs() <= most_step, "{value} after {last}");
            assert_eq!(value, second.value());
            last = value;
        }
    }
}
