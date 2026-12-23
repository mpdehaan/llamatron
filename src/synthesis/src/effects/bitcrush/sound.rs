// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Bitcrush: each sample held for as long as its Rate gives, the hold falling between samples where the rate puts it and
//! its step smoothed, then rounded to a converter's codes for its Bits, with triangular dither before the rounding when
//! asked.

use llamatron_core::editing::described::HasSettings;

use super::settings::BitcrushEffect;
use super::{BITS, DITHER, RATE};
use crate::dsp::{blep, OCTAVE, SHARE_BITS, SHARE_SHIFT, UNSEEDED, XORSHIFT_SHIFTS};
use crate::effects::sides::Side;
/// From this many bits on, Bitcrush leaves the level alone.
const MOST_CRUSHED_BITS: f64 = 16.0;

/// Where Bitcrush's dither starts before its instrument's number moves it, and how far apart two instruments' start.
const DITHER_SEED: u64 = crate::dsp::GOLDEN_GAMMA;
const SEED_STEP: u64 = 7_901;

/// Triangular noise from -1 to 1, the sum of two uniform draws, from a seeded xorshift.
#[inline]
fn dither_noise(state: &mut u64) -> f64 {
    let mut draw = || {
        let [first, second, third] = XORSHIFT_SHIFTS;
        *state ^= *state << first;
        *state ^= *state >> second;
        *state ^= *state << third;
        (*state >> SHARE_SHIFT) as f64 / (1u64 << SHARE_BITS) as f64
    };
    draw() + draw() - 1.0
}

/// Bitcrush's settings and what it keeps from sample to sample.
pub(crate) struct Bitcrush {
    /// Half the converter's codes, 0 for no rounding.
    levels: f64,
    /// Whether triangular noise of one code each way is added before the rounding, and its seeded state.
    dither: bool,
    noise: u64,
    /// The side of the sound it crushes, whose dither is its own.
    side: Side,
    /// The hold's rate as a share of the sample rate, 0 for no hold, and where the hold stands in its cycle.
    step: f64,
    phase: f64,
    held: f64,
    /// The input a sample before, from which a hold falling between samples takes its value.
    previous: f64,
    /// The share of a hold's step smoothing owed to the next sample.
    next: f64,
}

impl Bitcrush {
    /// Bitcrush from its object: its Bits, Dither and Rate in hertz, at a sample rate.
    pub(crate) fn compiled(effect: &BitcrushEffect, rate: f64) -> Bitcrush {
        let bits = effect.get(&BITS) as f64;
        let hold_rate = effect.get(&RATE) as f64;
        Bitcrush {
            levels: if bits < MOST_CRUSHED_BITS { OCTAVE.powf(bits - 1.0) } else { 0.0 },
            dither: effect.get(&DITHER),
            noise: noise_seed(UNSEEDED, Side::Middle),
            side: Side::Middle,
            step: if hold_rate > 0.0 && hold_rate < rate { hold_rate / rate } else { 0.0 },
            phase: 0.0,
            held: 0.0,
            previous: 0.0,
            next: 0.0,
        }
    }

    /// One sample crushed. With a Rate, the converter rounds the sample it takes at its clock's tick, before the
    /// hold's step is smoothed, as `BITCRUSHING.md` 3.5 says: rounded after the hold, the smoothing's in-between values
    /// would snap back onto the codes and the aliasing return at low Bits. With no Rate, each sample is rounded.
    #[inline]
    pub(crate) fn process(&mut self, dry: f64) -> f64 {
        if self.step <= 0.0 {
            return self.rounded(dry);
        }
        // The hold falls where its rate puts it, between samples, taking the input as it was at that moment, and its
        // step is smoothed over this sample and the next, so that any Rate stays in tune. After Plaits'
        // SampleRateReducer (plaits/dsp/fx/sample_rate_reducer.h, Emilie Gillet, MIT); our own implementation.
        let mut this = self.next;
        self.next = 0.0;
        self.phase += self.step;
        if self.phase >= 1.0 {
            self.phase -= 1.0;
            let after = self.phase / self.step;
            let taken = self.previous + (dry - self.previous) * (1.0 - after);
            let fresh = self.rounded(taken);
            let jump = fresh - self.held;
            this += jump * blep::this_sample(after);
            self.next += jump * blep::next_sample(after);
            self.held = fresh;
        }
        self.next += self.held;
        self.previous = dry;
        this
    }

    /// A sample rounded to the converter's codes, or as it is with no Bits set. A converter of n bits has 2^n codes,
    /// two's complement, from -2^(n-1) to 2^(n-1) - 1, so that silence stays silent and one bit gives two levels.
    /// Dither adds triangular noise of one code each way before the rounding, so that a quiet sound sinks into a soft
    /// hiss rather than into silence or a buzz that follows it.
    #[inline]
    fn rounded(&mut self, sample: f64) -> f64 {
        if self.levels <= 0.0 {
            return sample;
        }
        let shaken = if self.dither {
            sample * self.levels + dither_noise(&mut self.noise)
        } else {
            sample * self.levels
        };
        self.nearest_code(shaken)
    }

    /// The level of the code nearest a sample scaled to the codes.
    #[inline]
    fn nearest_code(&self, scaled: f64) -> f64 {
        scaled.round().clamp(-self.levels, self.levels - 1.0) / self.levels
    }

    /// The level that a level is rounded to with no dither, or itself with no Bits set.
    pub(crate) fn coded(&self, level: f64) -> f64 {
        if self.levels <= 0.0 {
            return level;
        }
        self.nearest_code(level * self.levels)
    }

    /// The effect with its dither off.
    pub(crate) fn without_dither(self) -> Bitcrush {
        Bitcrush { dither: false, ..self }
    }

    /// Back to rest.
    pub(crate) fn reset(&mut self) {
        self.phase = 0.0;
        self.held = 0.0;
        self.previous = 0.0;
        self.next = 0.0;
    }

    /// Go on from the Bitcrush an edit replaces: where its hold stood and what it held, the sample before, the share of
    /// a step owed to the next, and its dither's draws where both play one side's, so that the hold's cycle never
    /// starts again.
    pub(crate) fn carry(&mut self, from: &Bitcrush) {
        self.phase = from.phase;
        self.held = from.held;
        self.previous = from.previous;
        self.next = from.next;
        if self.side.shares_noises(from.side) {
            self.noise = from.noise;
        }
    }

    /// Play one side of a stereo sound: both sides are crushed alike, but each side's dither is its own noise.
    pub(crate) fn place_on(&mut self, side: Side) {
        self.side = side;
        self.noise = noise_seed(UNSEEDED, side);
    }

    /// Start its dither from the instrument's number and the play's seed, the side's own.
    pub(crate) fn seed(&mut self, number: u64) {
        self.noise = noise_seed(number, self.side);
    }
}

/// Where the dither of one side of an instrument's Bitcrush starts.
fn noise_seed(number: u64, side: Side) -> u64 {
    DITHER_SEED.wrapping_add(number.wrapping_mul(SEED_STEP)).wrapping_add(side.seed_offset())
}

#[cfg(test)]
mod tests {
    use llamatron_core::data::Data;
    use llamatron_math::constants::units::PAIR;

    use crate::constants::spec;
    use crate::dsp::testing::{self, TENTH_SECOND};
    use crate::dsp::{DECIBELS_A_DECADE, DECIBEL_BASE};
    use crate::effects::{bitcrush, compiled_effect};

    /// The tone the tests crush, in hertz, and how near a level counts as exact.
    const TONE_HERTZ: f64 = 220.0;
    const EXACT: f64 = 1e-6;

    /// A tenth of a second of the tests' tone at an amplitude.
    fn sine(amplitude: f64) -> Vec<f32> {
        (0..TENTH_SECOND).map(|place| testing::sine(TONE_HERTZ, amplitude, place) as f32).collect()
    }

    /// Bitcrush's Bits gives a converter's codes, two to the bits: one bit gives two levels, three bits eight.
    #[test]
    fn bitcrush_bits_give_two_to_the_bits_levels() {
        let one_bit_and_three = [(1, 2), (3, 8)];
        for (bits, codes) in one_bit_and_three {
            let mut crush = compiled_effect(&[
                (spec::EFFECT, bitcrush::constants::NAME.into()),
                (bitcrush::constants::BITS, Data::whole(bits)),
            ]);
            let mut buffer = sine(1.0);
            crush.apply(&mut buffer);
            let mut levels: Vec<i64> =
                buffer.iter().map(|sample| (*sample as f64 / EXACT).round() as i64).collect();
            levels.sort();
            levels.dedup();
            assert_eq!(levels.len(), codes, "{bits} bits");
        }
    }

    /// Whether the crush dithers.
    #[derive(Clone, Copy)]
    enum Dither {
        Off,
        On,
    }

    /// Dither keeps a quiet sound: at 8 bits a sine 56 dB down rounds to silence without it, and with it comes through
    /// under a hiss, its shape still there when the hiss is averaged away against the sine.
    #[test]
    fn bitcrush_dither_keeps_a_quiet_sound() {
        let (quiet_decibels, bits) = (-56.0, 8.0);
        let quiet = DECIBEL_BASE.powf(quiet_decibels / DECIBELS_A_DECADE);
        let heard = |dither: Dither| {
            let mut crush = compiled_effect(&[
                (spec::EFFECT, bitcrush::constants::NAME.into()),
                (bitcrush::constants::BITS, bits.into()),
                (bitcrush::constants::DITHER, matches!(dither, Dither::On).into()),
            ]);
            let mut buffer = sine(quiet);
            let original = buffer.clone();
            crush.apply(&mut buffer);
            let along: f64 =
                buffer.iter().zip(&original).map(|(out, sine)| *out as f64 * *sine as f64).sum();
            let energy: f64 = original.iter().map(|sine| *sine as f64 * *sine as f64).sum();
            along / energy
        };
        assert_eq!(heard(Dither::Off), 0.0, "rounded to silence");
        let kept = heard(Dither::On);
        let near = 0.2;
        assert!((kept - 1.0).abs() < near, "the sine comes through: {kept}");
    }

    /// Two instruments' Bitcrush dither with noises of their own, each seeded by its instrument's number.
    #[test]
    fn bitcrush_dither_is_each_instruments_own() {
        let (first, second, quiet, bits) = (1, 2, 0.01, 8.0);
        let heard = |number: u64| {
            let mut crush = compiled_effect(&[
                (spec::EFFECT, bitcrush::constants::NAME.into()),
                (bitcrush::constants::BITS, bits.into()),
                (bitcrush::constants::DITHER, true.into()),
            ]);
            crush.seed(number);
            let mut buffer = sine(quiet);
            crush.apply(&mut buffer);
            buffer
        };
        assert_eq!(heard(first), heard(first));
        assert_ne!(heard(first), heard(second));
    }

    /// Bitcrush rounds at its clock's tick, before the hold's step is smoothed: at 4 bits with a Rate, the smoothed steps
    /// keep values between the codes, which a rounding after the hold would snap back onto them, bringing the aliasing
    /// back at low Bits.
    #[test]
    fn bitcrush_rounds_at_the_tick_and_keeps_its_smoothed_steps() {
        let (bits, hold_rate) = (4.0, 7_000.0);
        let codes_each_way = 8.0;
        let mut crush = compiled_effect(&[
            (spec::EFFECT, bitcrush::constants::NAME.into()),
            (bitcrush::constants::BITS, bits.into()),
            (spec::RATE, hold_rate.into()),
        ]);
        let mut buffer = sine(1.0);
        crush.apply(&mut buffer);
        let off_the_codes = buffer
            .iter()
            .filter(|sample| {
                let code = f64::from(**sample) * codes_each_way;
                (code - code.round()).abs() > EXACT
            })
            .count();
        assert!(off_the_codes > 0, "the smoothing is snapped back onto the codes");
    }

    /// Bitcrush's Rate holds at its own rate even where it does not divide the sample rate: a ramp held at 6000 Hz at
    /// 44.1 kHz changes very nearly 6000 times a second, its holds evenly spread, not jumping between whole samples.
    #[test]
    fn bitcrush_rate_holds_at_its_own_rate() {
        let (hold_rate, cd_rate) = (6_000, 44_100);
        let uncrushed_bits = 16;
        let spec = Data::map_of(vec![
            (spec::EFFECT, bitcrush::constants::NAME.into()),
            (bitcrush::constants::BITS, Data::whole(uncrushed_bits)),
            (spec::RATE, Data::whole(hold_rate)),
        ]);
        let mut crush = crate::effects::compiled(&[spec], cd_rate as f64).remove(0);
        let hold_rate = hold_rate as f64;
        let tenths_a_second = 10;
        let (second, tenth) = (cd_rate as usize, cd_rate as usize / tenths_a_second);
        let mut buffer: Vec<f32> = (0..second).map(|place| place as f32 / second as f32).collect();
        crush.apply(&mut buffer);
        // Each hold is a step up, smoothed over two samples: count each run of rising samples once.
        let flat = 1e-7;
        let rises: Vec<bool> =
            buffer.windows(PAIR).map(|pair| (pair[1] - pair[0]) as f64 > flat).collect();
        let steps = rises.windows(PAIR).filter(|pair| pair[1] && !pair[0]).count();
        let share_off = 0.02;
        assert!((steps as f64 - hold_rate).abs() < hold_rate * share_off, "{steps}");
        // And each step of the ramp is as high as the next, as a hold every 1/6000 s makes it; holds landing only on
        // whole samples, seven or eight apart, would make steps an eighth apart.
        // A step is smoothed over two samples, one of which may be nearly flat, so rises fewer than two flat samples apart
        // are one step.
        let mut heights = Vec::new();
        let (mut height, mut flats) = (0.0, 0);
        let (settled, stretch) = (tenth, second - tenth - tenth);
        for pair in buffer.windows(PAIR).skip(settled).take(stretch) {
            let rise = (pair[1] - pair[0]) as f64;
            if rise > flat {
                height += rise;
                flats = 0;
            } else {
                flats += 1;
                if flats >= PAIR && height > 0.0 {
                    heights.push(height);
                    height = 0.0;
                }
            }
        }
        // The first and last steps are cut by the stretch's ends.
        let whole = &heights[1..heights.len() - 1];
        let (lowest, highest) = whole
            .iter()
            .fold((f64::MAX, f64::MIN), |(low, high), each| (low.min(*each), high.max(*each)));
        let even = 1.05;
        assert!(highest / lowest < even, "{highest} against {lowest}");
    }
}
