// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The gain a fade sets on one built-in instrument or one FluidSynth channel, reached smoothly and applied to its sound
//! before its submixer.

use llamatron_synthesis::dsp::decibel_gain;

use super::VALUE_PART;
use crate::constants::wire::{FADE_HUNDREDTHS, QUIETEST_FADE_DECIBELS};

/// The gain of a sound no fade turns down, which passes it through untouched.
const FULL: f32 = 1.0;
/// How long the gain takes to reach most of the way (all but a share of 1/e) to a new level, in seconds, so that a
/// step between two levels and a fade's stop to silence never click.
const SMOOTHING_SECONDS: f64 = 0.02;
/// How near its level the gain stands when it is taken to have reached it.
const SETTLED: f32 = 1.0e-6;

/// Whether the sound a gain turns was silent through the last block, so that a new gain is taken at once, or sounded,
/// so that it is reached smoothly.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum LastBlock {
    Silent,
    Sounded,
}

/// A fade's gain on one sound: the coarse part of a gain being sent, waiting for its fine part; the gain to reach; the
/// gain now; how far toward it each sample moves; and whether the sound was silent through the last block.
pub(crate) struct FadeGain {
    coarse: f64,
    target: f32,
    current: f32,
    step: f32,
    last_block: LastBlock,
}

impl FadeGain {
    /// A gain at full, smoothed at a sample rate, on a sound not yet heard.
    pub(crate) fn new(rate: f64) -> FadeGain {
        let step = 1.0 - (-1.0 / (SMOOTHING_SECONDS * rate)).exp();
        FadeGain {
            coarse: 0.0,
            target: FULL,
            current: FULL,
            step: step as f32,
            last_block: LastBlock::Silent,
        }
    }

    /// Take a gain's coarse part, which waits for its fine part.
    pub(crate) fn set_coarse(&mut self, value: f64) {
        self.coarse = value;
    }

    /// Take a gain's fine part, which with the coarse part before it sets the gain to reach.
    pub(crate) fn set_fine(&mut self, value: f64) {
        self.aim(gain_of(self.coarse * VALUE_PART + value) as f32);
    }

    /// Head back to full gain, as stopping everything does.
    pub(crate) fn return_to_full(&mut self) {
        self.aim(FULL);
    }

    /// Set the gain to reach: at once where the sound was silent through the last block, so that a sound starting in
    /// this block, such as a drum's attack, is heard at the new gain from its first sample, never at the old one while
    /// the gain moves; smoothly where it sounded, so that the gain never steps under a sound.
    fn aim(&mut self, target: f32) {
        self.target = target;
        if self.last_block == LastBlock::Silent {
            self.current = target;
        }
    }

    /// Take the sound to have been silent through a block: the gain stands at the gain to reach, and takes a new one at
    /// once until the sound is heard again.
    pub(crate) fn rest(&mut self) {
        self.current = self.target;
        self.last_block = LastBlock::Silent;
    }

    /// Turn a block's sound, one side or both, by the gain, moving smoothly toward the gain to reach; a silent block
    /// rests the gain, and a sound at full gain and staying there passes through untouched.
    pub(crate) fn apply(&mut self, left: &mut [f32], mut right: Option<&mut [f32]>) {
        if is_silent(left, right.as_deref()) {
            self.rest();
            return;
        }
        self.last_block = LastBlock::Sounded;
        if self.current == FULL && self.target == FULL {
            return;
        }
        for place in 0..left.len() {
            self.current += (self.target - self.current) * self.step;
            if (self.target - self.current).abs() < SETTLED {
                self.current = self.target;
            }
            left[place] *= self.current;
            if let Some(right) = right.as_deref_mut() {
                right[place] *= self.current;
            }
        }
    }
}

/// Whether a block's sound, one side or both, is silent: every sample nothing.
fn is_silent(left: &[f32], right: Option<&[f32]>) -> bool {
    left.iter().chain(right.unwrap_or_default()).all(|sample| *sample == 0.0)
}

/// The gain a fade's value carries: silence for 0, else its decibels above the quietest gain carried as a factor.
fn gain_of(value: f64) -> f64 {
    if value <= 0.0 {
        return 0.0;
    }
    decibel_gain(value / FADE_HUNDREDTHS as f64 + QUIETEST_FADE_DECIBELS as f64)
}

#[cfg(test)]
mod tests {
    use super::*;

    const RATE: f64 = 48_000.0;
    /// How many smoothing times a gain is given to settle.
    const SMOOTHING_TIMES: f64 = 20.0;
    const SILENT: i64 = 0;

    /// Whether a gain's sound was heard in the block before its value is sent.
    #[derive(Clone, Copy)]
    enum HeardBefore {
        Silence,
        Sound,
    }

    /// A gain set to a value sent in its two parts, after a block of silence or of sound.
    fn gain_set_to(value: i64, before: HeardBefore) -> FadeGain {
        let mut gain = FadeGain::new(RATE);
        let mut block = match before {
            HeardBefore::Silence => [0.0_f32; BLOCK],
            HeardBefore::Sound => [FULL; BLOCK],
        };
        gain.apply(&mut block, None);
        let part = VALUE_PART as i64;
        gain.set_coarse((value / part) as f64);
        gain.set_fine((value % part) as f64);
        gain
    }

    /// The samples of one block the engine renders.
    const BLOCK: usize = 128;

    /// Samples at full level, long enough for a gain to settle.
    fn settling_sound() -> Vec<f32> {
        vec![FULL; (RATE * SMOOTHING_SECONDS * SMOOTHING_TIMES) as usize]
    }

    #[test]
    fn a_sound_at_full_gain_passes_through_untouched() {
        let mut gain = FadeGain::new(RATE);
        let sound = [0.25_f32, -0.5, 0.75];
        let mut left = sound;
        gain.apply(&mut left, None);
        assert_eq!(left, sound);
    }

    /// A gain six decibels down, sent as its value while a sound is heard, turns the sound down to its level smoothly,
    /// both sides alike.
    #[test]
    fn a_gain_sent_in_two_parts_turns_the_sound_down_smoothly_to_its_level() {
        let decibels = -6;
        let value = (decibels - QUIETEST_FADE_DECIBELS) * FADE_HUNDREDTHS;
        let mut gain = gain_set_to(value, HeardBefore::Sound);
        let (mut left, mut right) = (settling_sound(), settling_sound());
        gain.apply(&mut left, Some(&mut right));
        let level = decibel_gain(decibels as f64) as f32;
        let (first_sample_least, nearest) = (0.99, 1.0e-4);
        assert!(left[0] > first_sample_least, "the first sample barely moves: {}", left[0]);
        let last = left[left.len() - 1];
        assert!((last - level).abs() < nearest, "settled at {last}, not {level}");
        assert_eq!(left, right);
    }

    /// A value of 0 sent while a sound is heard is silence, reached smoothly, never in one step.
    #[test]
    fn a_gain_of_nothing_stops_the_sound_smoothly() {
        let mut gain = gain_set_to(SILENT, HeardBefore::Sound);
        let mut left = settling_sound();
        gain.apply(&mut left, None);
        let neighbors = 2;
        let largest_step =
            left.windows(neighbors).map(|pair| (pair[0] - pair[1]).abs()).fold(0.0, f32::max);
        let most_step = 0.01;
        assert!(largest_step < most_step, "a step of {largest_step}");
        assert_eq!(left[left.len() - 1], 0.0);
    }

    /// A value of 0 sent after a block of silence, as a fade from silence starts with its first hit, silences the sound
    /// from its first sample, never letting the hit's start through at the gain before.
    #[test]
    fn a_gain_sent_after_silence_turns_the_sound_from_its_first_sample() {
        let mut gain = gain_set_to(SILENT, HeardBefore::Silence);
        let mut left = settling_sound();
        gain.apply(&mut left, None);
        assert!(left.iter().all(|sample| *sample == 0.0), "the first sample is {}", left[0]);
    }

    /// A gain whose sound fell silent for a block takes the next value at once, though it sounded before.
    #[test]
    fn a_gain_whose_sound_fell_silent_takes_its_next_value_at_once() {
        let mut gain = FadeGain::new(RATE);
        let (mut sound, mut silence) = ([FULL; BLOCK], [0.0_f32; BLOCK]);
        gain.apply(&mut sound, None);
        gain.apply(&mut silence, None);
        gain.set_fine(SILENT as f64);
        let mut left = settling_sound();
        gain.apply(&mut left, None);
        assert_eq!(left[0], 0.0);
    }
}
