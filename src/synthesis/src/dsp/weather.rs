// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Slow drift as weather that never repeats: seeded noise read at any moment with no history, its power spread evenly
//! over the octaves from about a hundredth of a hertz to a few hertz, as an analog part's flicker noise is.
//!
//! Each of six layers is a lattice of hashed values a fixed time apart, read along a Catmull-Rom cubic between them;
//! the layers' times are a factor of three apart and their sizes equal, which approximates a 1/f spectrum (Kasdin,
//! "Discrete simulation of colored noise and stochastic processes and 1/f^a power law noise generation", Proceedings of
//! the IEEE, 1995; `../llamatron_designs/notes/research/virtual_analog.md`, section 2.1). The implementation here is
//! our own.

use super::{
    GOLDEN_GAMMA, HALF, SHARE_BITS, SHARE_SHIFT, SPLITMIX_LAST, SPLITMIX_MULTIPLIERS,
    SPLITMIX_SHIFTS,
};

/// Each layer's time between lattice points, in seconds.
const LAYER_SECONDS: [f64; 6] = [90.0, 30.0, 10.0, 3.3, 1.1, 0.37];
/// What scales the layers' sum to a spread of about one: a uniform draw's spread is one over the root of three, the
/// Catmull-Rom cubic's between points keeps about four fifths of it, and six layers add their powers.
const SPREAD_SCALE: f64 = 0.95;
/// What mixes a layer's place into the seed, an odd constant apart from the golden ratio's that mixes the point's.
const LAYER_MIX: u64 = 0xD1B5_4A32_D192_ED03;
/// The four lattice points a cubic runs through, from the one before a place to the one two after it.
const CUBIC_POINTS: [i64; 4] = [-1, 0, 1, 2];
/// The Catmull-Rom cubic's weights.
const CUBIC_TWO: f64 = 2.0;
const CUBIC_THREE: f64 = 3.0;
const CUBIC_FOUR: f64 = 4.0;
const CUBIC_FIVE: f64 = 5.0;
/// The furthest the cubic swings past points from -1 to 1: midway between two alike with their neighbors opposite.
const CUBIC_PEAK: f64 = 1.25;

/// One seed's weather.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Weather {
    seed: u64,
}

impl Weather {
    pub(crate) fn new(seed: u64) -> Weather {
        Weather { seed }
    }

    /// The weather at a moment in seconds, from about -3 to 3, its spread about one.
    pub(crate) fn at(self, seconds: f64) -> f64 {
        let sum: f64 = LAYER_SECONDS
            .iter()
            .enumerate()
            .map(|(layer, spacing)| self.layer(layer, seconds / spacing))
            .sum();
        sum * SPREAD_SCALE / (LAYER_SECONDS.len() as f64).sqrt() * CUBIC_THREE.sqrt()
    }

    /// One path alone, from -1 to 1, at a place counted in the points it runs through, each a new draw, so that it heads
    /// a new way about once a point and never repeats.
    pub(crate) fn path(self, place: f64) -> f64 {
        self.layer(0, place) / CUBIC_PEAK
    }

    /// One layer at a place counted in its lattice's points, along the cubic through the four points about it.
    fn layer(self, layer: usize, place: f64) -> f64 {
        let whole = place.floor();
        let along = place - whole;
        let point = |offset: i64| self.value(layer, whole as i64 + offset);
        let [before, start, end, after] = CUBIC_POINTS.map(point);
        HALF * (CUBIC_TWO * start
            + (end - before) * along
            + (CUBIC_TWO * before - CUBIC_FIVE * start + CUBIC_FOUR * end - after) * along * along
            + (CUBIC_THREE * (start - end) + after - before) * along * along * along)
    }

    /// A lattice point's value, from -1 to 1: one SplitMix64 step of the seed, the layer and the point.
    fn value(self, layer: usize, point: i64) -> f64 {
        let mut bits = self.seed
            ^ (layer as u64 + 1).wrapping_mul(LAYER_MIX)
            ^ (point as u64).wrapping_mul(GOLDEN_GAMMA);
        bits = (bits ^ (bits >> SPLITMIX_SHIFTS[0])).wrapping_mul(SPLITMIX_MULTIPLIERS[0]);
        bits = (bits ^ (bits >> SPLITMIX_SHIFTS[1])).wrapping_mul(SPLITMIX_MULTIPLIERS[1]);
        bits ^= bits >> SPLITMIX_SHIFTS[SPLITMIX_LAST];
        CUBIC_TWO * ((bits >> SHARE_SHIFT) as f64 / (1u64 << SHARE_BITS) as f64) - 1.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SEED: u64 = 7;
    const READS_A_SECOND: f64 = 10.0;
    const MINUTES: f64 = 600.0;

    fn reads() -> Vec<f64> {
        let weather = Weather::new(SEED);
        (0..(MINUTES * READS_A_SECOND) as usize)
            .map(|read| weather.at(read as f64 / READS_A_SECOND))
            .collect()
    }

    /// The weather's spread over ten minutes is about one.
    #[test]
    fn the_weathers_spread_is_about_one() {
        let values = reads();
        let mean = values.iter().sum::<f64>() / values.len() as f64;
        let spread =
            (values.iter().map(|value| (value - mean).powi(crate::dsp::SQUARED)).sum::<f64>()
                / values.len() as f64)
                .sqrt();
        let (least, most) = (0.6, 1.5);
        assert!(spread > least && spread < most, "{spread}");
    }

    /// The weather is read the same at a moment whatever was read before, and moves smoothly.
    #[test]
    fn the_weather_is_the_same_at_a_moment_and_moves_smoothly() {
        let weather = Weather::new(SEED);
        let moment = 123.456;
        assert_eq!(weather.at(moment), Weather::new(SEED).at(moment));
        let millisecond = 0.001;
        let most_change = 0.01;
        assert!((weather.at(moment + millisecond) - weather.at(moment)).abs() < most_change);
    }

    /// Two seeds give two different weathers.
    #[test]
    fn two_seeds_give_two_weathers() {
        let moment = 42.0;
        assert_ne!(Weather::new(SEED).at(moment), Weather::new(SEED + 1).at(moment));
    }
}
