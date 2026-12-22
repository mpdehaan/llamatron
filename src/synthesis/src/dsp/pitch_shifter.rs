// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A pitch shifter of long grains, for a sound that passes through a reverb's diffusion before it is heard: the sound
//! is written into a line, and four grains at a time read it back faster or slower by the ratio, each windowed by a
//! Hann window a quarter of a grain after the one before, so that the windows' sum and their powers' sum stand still
//! (`../llamatron_designs/notes/research/shimmer.md`, sections 3.1 to 3.3, and
//! `../llamatron_designs/notes/synthesis/EFFECTS_RESEARCH.md`, 7.10). Each grain starts at a seeded random delay, a whole number of samples, so that no two grains' phases stand
//! in a fixed relation and no comb forms; a grain keeps the ratio it started with to its end. The feed loses its
//! bass, which grains this long would smear, and for a ratio over one passes a halfband first, so that reading up to
//! twice as fast folds nothing back down; the grains pass a low-pass of their own after.

use std::f64::consts::TAU;

use super::delay_line::DelayLine;
use super::halfband::HalfbandLowPass;
use super::{Biquad, Random, BUTTERWORTH_Q, HALF};

/// How many grains sound at once, each starting a quarter of a grain after the one before.
const GRAINS: usize = 4;
/// What each grain is scaled by, so that four Hann windows' powers, which sum to three halves, sum to one.
const GRAIN_SCALE: f64 = 0.816_496_580_927_726;
/// The fewest samples a grain reads behind the newest, and the most its seeded start lies further back, in seconds:
/// longer than a period of the lowest tone the feed keeps.
const NEAREST_DELAY: f64 = 8.0;
const JITTER_SECONDS: f64 = 0.03;
/// Below this the feed is cut, by a two-pole high-pass.
const FEED_CUT_HERTZ: f64 = 120.0;
/// The highest ratio a shifter reads at, which its halfband keeps from folding.
pub(crate) const MOST_RATIO: f64 = 2.0;

/// One grain: the delay it started at, and how many samples it has sounded.
#[derive(Clone, Copy, Debug, Default)]
struct Grain {
    start_delay: f64,
    age: usize,
}

pub(crate) struct PitchShifter {
    feed_cut: Biquad,
    anti_alias: HalfbandLowPass,
    line: DelayLine,
    /// The Hann window over one grain, a value a sample.
    window: Vec<f64>,
    grains: [Grain; GRAINS],
    /// The grain that starts next, and the samples until it does.
    next: usize,
    countdown: usize,
    ratio: f64,
    jitter: f64,
    random: Random,
    tone: Biquad,
}

impl PitchShifter {
    /// A shifter of a ratio from a half to two, its grains a length in seconds, its output's low-pass at a frequency,
    /// at a sample rate.
    pub(crate) fn new(ratio: f64, grain_seconds: f64, tone_hertz: f64, rate: f64) -> PitchShifter {
        let ratio = ratio.clamp(HALF, MOST_RATIO);
        let length = (grain_seconds * rate).round().max(GRAINS as f64) as usize;
        let jitter = (JITTER_SECONDS * rate).round();
        let travel = (ratio - 1.0).abs() * length as f64;
        let longest = (travel + NEAREST_DELAY + jitter).ceil() as usize + GRAINS;
        let window =
            (0..length).map(|age| HALF - HALF * (TAU * age as f64 / length as f64).cos()).collect();
        let hop = length / GRAINS;
        let grains = std::array::from_fn(|place| Grain {
            start_delay: NEAREST_DELAY + if ratio > 1.0 { travel } else { 0.0 },
            age: place * hop,
        });
        PitchShifter {
            feed_cut: Biquad::high_pass(FEED_CUT_HERTZ, BUTTERWORTH_Q, rate),
            anti_alias: HalfbandLowPass::default(),
            line: DelayLine::new(longest),
            window,
            grains,
            next: 0,
            countdown: hop,
            ratio,
            jitter,
            random: Random::new(0),
            tone: Biquad::low_pass(tone_hertz, BUTTERWORTH_Q, rate),
        }
    }

    /// Draw the grains' starts from a seed of their own.
    pub(crate) fn seed(&mut self, seed: u64) {
        self.random = Random::new(seed);
    }

    pub(crate) fn reset(&mut self) {
        self.feed_cut.reset();
        self.anti_alias.reset();
        self.line.reset();
        self.tone.reset();
    }

    #[inline]
    pub(crate) fn process(&mut self, input: f64) -> f64 {
        let mut feed = self.feed_cut.process(input);
        if self.ratio > 1.0 {
            feed = self.anti_alias.process(feed);
        }
        self.line.push(feed);
        self.countdown -= 1;
        if self.countdown == 0 {
            self.start_grain();
        }
        let length = self.window.len();
        let mut sum = 0.0;
        for grain in self.grains.iter_mut().filter(|grain| grain.age < length) {
            let delay = grain.start_delay - (self.ratio - 1.0) * grain.age as f64;
            sum += self.window[grain.age] * self.line.read(delay);
            grain.age += 1;
        }
        self.tone.process(sum * GRAIN_SCALE)
    }

    /// The next grain starts afresh at a seeded whole number of samples back, as far again as it will travel where it
    /// reads faster than the sound is written.
    fn start_grain(&mut self) {
        let travel = (self.ratio - 1.0) * self.window.len() as f64;
        let drawn = (self.random.uniform() * self.jitter).round();
        let grain = &mut self.grains[self.next];
        grain.start_delay = NEAREST_DELAY + drawn + travel.max(0.0);
        grain.age = 0;
        self.next = (self.next + 1) % GRAINS;
        self.countdown = self.window.len() / GRAINS;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dsp::spectrum::harmonic_share;
    use crate::dsp::testing::{sine, RATE, SECOND, TWO_SECONDS};

    const GRAIN_SECONDS: f64 = 0.12;
    const OPEN_TONE_HERTZ: f64 = 18_000.0;
    /// The tone shifted, and the fundamental whose harmonics the shifted tone and the tone itself fall on.
    const TONE_HERTZ: f64 = 400.0;
    const FUNDAMENTAL: usize = 200;

    /// Two seconds of a steady tone through a shifter of a ratio, its second second.
    fn shifted(ratio: f64) -> Vec<f64> {
        let mut shifter = PitchShifter::new(ratio, GRAIN_SECONDS, OPEN_TONE_HERTZ, RATE);
        let seed = 7;
        shifter.seed(seed);
        let played: Vec<f64> =
            (0..TWO_SECONDS).map(|place| shifter.process(sine(TONE_HERTZ, 1.0, place))).collect();
        played[SECOND..].to_vec()
    }

    /// An octave up, a fifth up and an octave down each move a tone's energy to its new pitch: at least nine tenths of
    /// it there, and under a hundredth left at the tone's own.
    #[test]
    fn each_ratio_moves_a_tone_to_its_new_pitch() {
        let fifth = 1.498_307_076_876_681;
        let (octave_up, octave_down) = (2.0, 0.5);
        // The harmonics of 200 Hz the shifted tone lands on: 800 Hz, 600 Hz (a fifth over 400) and 200 Hz.
        let landings = [(octave_up, 4), (fifth, 3), (octave_down, 1)];
        let (most_share, least_share) = (0.9, 0.01);
        let own = 2;
        for (ratio, harmonic) in landings {
            let played = shifted(ratio);
            let moved = harmonic_share(&played, SECOND, FUNDAMENTAL, &[harmonic]);
            let left = harmonic_share(&played, SECOND, FUNDAMENTAL, &[own]);
            assert!(moved > most_share, "{ratio}: {moved:.3} moved");
            assert!(left < least_share, "{ratio}: {left:.3} left");
        }
    }

    /// The grains' power sums to one: a steady tone comes out of an octave up within 2 dB of its own power.
    #[test]
    fn its_power_is_the_tones_own() {
        let played = shifted(MOST_RATIO);
        let power = played.iter().map(|sample| sample * sample).sum::<f64>() / played.len() as f64;
        let tone_power = HALF;
        let decibels = crate::dsp::DECIBELS_A_POWER_DECADE * (power / tone_power).log10();
        let near = 2.0;
        assert!(decibels.abs() < near, "{decibels:.2} dB");
    }
}
