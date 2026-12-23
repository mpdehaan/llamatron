// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The gain a fade sets on one built-in instrument or one FluidSynth channel, told in two parts and applied to its sound
//! before its submixer.

use llamatron_synthesis::dsp::decibel_gain;

use super::VALUE_PART;
use crate::constants::wire::{FADE_HUNDREDTHS, QUIETEST_FADE_DECIBELS};
use crate::mixers::level::{SoundLevel, FULL};

/// A fade's gain on one sound: the coarse part of a gain being sent, waiting for its fine part, and the level it turns
/// the sound to.
pub(crate) struct FadeGain {
    coarse: f64,
    level: SoundLevel,
}

impl FadeGain {
    /// A gain at full, smoothed at a sample rate, on a sound not yet heard.
    pub(crate) fn new(rate: f64) -> FadeGain {
        FadeGain { coarse: 0.0, level: SoundLevel::new(FULL, rate) }
    }

    /// Take a gain's coarse part, which waits for its fine part.
    pub(crate) fn set_coarse(&mut self, value: f64) {
        self.coarse = value;
    }

    /// Take a gain's fine part, which with the coarse part before it sets the gain to reach.
    pub(crate) fn set_fine(&mut self, value: f64) {
        self.level.aim(gain_of(self.coarse * VALUE_PART + value) as f32);
    }

    /// Head back to full gain, as stopping everything does.
    pub(crate) fn return_to_full(&mut self) {
        self.level.aim(FULL);
    }

    /// Take the sound to have been silent through a block, so that a new gain is taken at once.
    pub(crate) fn rest(&mut self) {
        self.level.rest();
    }

    /// Turn a block's sound, one side or both, by the gain.
    pub(crate) fn apply(&mut self, left: &mut [f32], right: Option<&mut [f32]>) {
        self.level.turn(left, right);
    }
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
    use crate::mixers::level::SMOOTHING_SECONDS;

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
