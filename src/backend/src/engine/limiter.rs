// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The output's peak limiter: one gain for both sides, so that a loud sound at one side never moves the picture between
//! them, that keeps every sample at or under a ceiling. It looks ahead within the chunk it is given and adds no delay:
//! its gain goes down to each peak by the gentlest path that is in time for every later peak of the chunk, and rises
//! back at 30 dB a second.

use llamatron_synthesis::dsp::{decibel_gain, MOST_FRAMES};

use crate::constants::audio::STEREO;

/// The loudest sample the output reaches, 6 dB under full scale, so that two outputs that the computer adds together,
/// a song's and that of the keys played over it, come to full scale at most.
pub(super) const CEILING: f64 = 0.5;
const RELEASE_DB_PER_SECOND: f64 = 30.0;
/// The gain of a limiter that turns nothing down.
const WHOLE: f64 = 1.0;

/// A place of the chunk, counted in samples from the last one of the chunk before, and the most gain it may have there.
#[derive(Clone, Copy)]
struct GainLimit {
    place: f64,
    gain: f64,
}

impl GainLimit {
    /// How fast a gain rises on a straight line from this limit to a later one, a sample.
    fn slope_to(self, later: GainLimit) -> f64 {
        (later.gain - self.gain) / (later.place - self.place)
    }
}

/// The limiter: its gain at the last sample, how much the gain rises a sample, and the corners of the path it takes
/// through a chunk.
pub(super) struct Limiter {
    gain: f64,
    rise: f64,
    corners: Vec<GainLimit>,
}

impl Limiter {
    pub(super) fn new(rate: f64) -> Limiter {
        Limiter {
            gain: WHOLE,
            rise: decibel_gain(RELEASE_DB_PER_SECOND / rate),
            corners: Vec::with_capacity(MOST_FRAMES + 1),
        }
    }

    /// Turn a chunk's two sides down by one gain to the ceiling: the least gain it took.
    pub(super) fn limit(&mut self, sides: [&mut [f64]; STEREO]) -> f64 {
        let [left, right] = sides;
        let is_loud = |sample: &f64| sample.abs() > CEILING;
        if self.gain >= WHOLE && !left.iter().any(is_loud) && !right.iter().any(is_loud) {
            return WHOLE;
        }
        self.find_path(left, right);
        let mut least = WHOLE;
        let mut corner = 0;
        for (place, (left, right)) in left.iter_mut().zip(right.iter_mut()).enumerate() {
            let place = (place + 1) as f64;
            while self.corners[corner + 1].place < place {
                corner += 1;
            }
            let (from, to) = (self.corners[corner], self.corners[corner + 1]);
            let path = from.gain + from.slope_to(to) * (place - from.place);
            self.gain = (self.gain * self.rise).min(path).min(allowed_gain(*left, *right));
            *left *= self.gain;
            *right *= self.gain;
            least = least.min(self.gain);
        }
        least
    }

    /// Find the corners of the gentlest path from the last chunk's gain that passes over no sample's allowed gain: the
    /// lower convex hull of the gains, by Andrew's monotone chain ("Another efficient algorithm for convex hulls in two
    /// dimensions", Information Processing Letters 9, 1979).
    fn find_path(&mut self, left: &[f64], right: &[f64]) {
        self.corners.clear();
        self.corners.push(GainLimit { place: 0.0, gain: self.gain });
        for (place, (left, right)) in left.iter().zip(right).enumerate() {
            let next = GainLimit { place: (place + 1) as f64, gain: allowed_gain(*left, *right) };
            while let [.., before, last] = self.corners[..] {
                if before.slope_to(last) < last.slope_to(next) {
                    break;
                }
                self.corners.pop();
            }
            self.corners.push(next);
        }
    }
}

/// The most gain two sides' samples may have and stay under the ceiling.
fn allowed_gain(left: f64, right: f64) -> f64 {
    CEILING / left.abs().max(right.abs()).max(CEILING)
}

#[cfg(test)]
mod tests {
    use llamatron_math::constants::units::PAIR;
    use llamatron_synthesis::dsp::testing::{decibels, sine, RATE, SECOND};

    use super::*;

    const CHUNK: usize = 128;
    const TONE: f64 = 480.0;
    /// A level twice the ceiling, a quiet one, and how near two numbers worked out alike are.
    const LOUD: f64 = 2.0 * CEILING;
    const QUIET: f64 = 0.1;
    const EXACT: f64 = 1e-9;

    /// Two sides, each made by the place of its sample, through a fresh limiter a chunk at a time: what comes out.
    fn limited(
        frames: usize,
        left: impl Fn(usize) -> f64,
        right: impl Fn(usize) -> f64,
    ) -> [Vec<f64>; STEREO] {
        let mut limiter = Limiter::new(RATE);
        let [mut left, mut right]: [Vec<f64>; STEREO] =
            [(0..frames).map(left).collect(), (0..frames).map(right).collect()];
        for (left, right) in left.chunks_mut(CHUNK).zip(right.chunks_mut(CHUNK)) {
            limiter.limit([left, right]);
        }
        [left, right]
    }

    /// A tone twice the ceiling at the left alone turns a quiet one at the right down as much as itself, and no sample
    /// passes the ceiling.
    #[test]
    fn a_loud_side_turns_both_sides_down_alike() {
        let [left, right] =
            limited(SECOND, |place| sine(TONE, LOUD, place), |place| sine(TONE, QUIET, place));
        let most = left.iter().fold(0.0_f64, |most, sample| most.max(sample.abs()));
        assert!((most - CEILING).abs() < EXACT, "{most}");
        let apart =
            left.iter().zip(&right).map(|(left, right)| (left / LOUD - right / QUIET).abs());
        assert!(apart.fold(0.0, f64::max) < EXACT);
    }

    /// A burst twice the ceiling, starting halfway through a chunk under a steady level, turns the level down by less
    /// than a quarter of a decibel from one sample to the next, before it, through it and after it.
    #[test]
    fn a_burst_is_limited_with_no_step_in_the_gain() {
        let (most_step, chunks_before) = (0.25, 100);
        let burst_from = chunks_before * CHUNK + CHUNK / 2;
        let burst_until = burst_from + CHUNK;
        let [_, gained] = limited(
            SECOND,
            |place| if (burst_from..burst_until).contains(&place) { LOUD } else { 0.0 },
            |_| QUIET,
        );
        let steps = gained.windows(PAIR).map(|pair| decibels(pair[1] / pair[0]).abs());
        let largest = steps.fold(0.0, f64::max);
        assert!(largest < most_step, "{largest} dB");
        let least = gained.iter().copied().fold(f64::INFINITY, f64::min);
        assert!((least / QUIET - CEILING / LOUD).abs() < EXACT, "the burst was limited: {least}");
    }

    /// A chunk under the ceiling passes untouched, sample for sample.
    #[test]
    fn a_sound_under_the_ceiling_passes_untouched() {
        let just_under = 0.99;
        let level = just_under * CEILING;
        let [left, right] =
            limited(SECOND, |place| sine(TONE, level, place), |place| sine(TONE, -level, place));
        assert!(left.iter().enumerate().all(|(place, out)| *out == sine(TONE, level, place)));
        assert!(right.iter().enumerate().all(|(place, out)| *out == sine(TONE, -level, place)));
    }
}
