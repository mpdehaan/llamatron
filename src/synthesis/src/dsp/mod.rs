// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Small pieces of signal processing every part shares: a biquad section and its designs (Butterworth low and high
//! passes, a band pass by center and Q), and a seeded random source, so that a drum hit renders the same every time.

pub(crate) mod averaged_table;
pub(crate) mod bass_drive;
pub(crate) mod blep;
pub(crate) mod circuit;
pub(crate) mod clocked_line;
pub(crate) mod cubic;
pub(crate) mod cutoff;
pub(crate) mod delay_line;
pub(crate) mod ear;
pub(crate) mod ear_weighting;
pub(crate) mod edited_filter;
pub(crate) mod energy_tail;
pub(crate) mod first_order_shelf;
pub(crate) mod follower;
pub(crate) mod four_stages;
pub(crate) mod halfband;
pub(crate) mod hiss;
pub(crate) mod knob_sweep;
pub(crate) mod matched_low_pass;
pub(crate) mod one_pole;
pub(crate) mod oversample;
pub(crate) mod passive_network;
pub(crate) mod pitch_shifter;
pub(crate) mod resample;
pub(crate) mod response;
pub(crate) mod saturation;
pub mod smoother;
pub(crate) mod steps;
pub mod stereo_chorus;
pub(crate) mod svf;
pub(crate) mod tape_transport;
pub mod threads;
pub(crate) mod tone_network;
pub(crate) mod triode;
pub(crate) mod tube_stage;
pub(crate) mod turning_network;
pub(crate) mod unison;
pub(crate) mod volts;
pub(crate) mod wander;
pub(crate) mod weather;
pub mod windowed_spectrum;

#[cfg(test)]
pub(crate) mod spectrum;
#[cfg(any(test, feature = "testing"))]
pub mod testing;

use std::f64::consts::TAU;

use llamatron_math::constants::units;
use llamatron_math::constants::units::PAIR;
use llamatron_math::Rational;
use llamatron_midi::{MAX_CC_NUMBER, MAX_MIDI_NUMBER};
use llamatron_music_theory::constants::units::HALF_STEPS_PER_OCTAVE;

use self::response::Response;

/// A hundred percent, the seconds of a minute and the quarter notes of a whole note, as the synthesis reckons them.
pub const PERCENT: f64 = units::PERCENT as f64;
pub const SECONDS_A_MINUTE: f64 = units::SECONDS_A_MINUTE as f64;
pub const QUARTERS_A_WHOLE_NOTE: f64 =
    llamatron_music_theory::constants::units::QUARTERS_A_WHOLE_NOTE as f64;
/// The highest velocity and controller value, and middle C's note number, as the synthesis reckons them.
pub const MAX_VELOCITY: f64 = llamatron_midi::MAX_VELOCITY as f64;
pub const MAX_CC_VALUE: f64 = llamatron_midi::MAX_CC_VALUE as f64;
pub const MIDDLE_C: f64 = llamatron_midi::MIDDLE_C as f64;
/// The highest note number and controller number, as the bytes of a message.
pub const HIGHEST_NOTE: u8 = MAX_MIDI_NUMBER as u8;
pub(crate) const HIGHEST_CONTROL: u8 = MAX_CC_NUMBER as u8;

/// The ratio an octave multiplies a frequency by, and the semitones of an octave.
pub(crate) const OCTAVE: f64 = 2.0;
pub const SEMITONES_AN_OCTAVE: f64 = HALF_STEPS_PER_OCTAVE as f64;
/// The cents of a half step.
pub const CENTS_A_SEMITONE: f64 = 100.0;
/// The cents of an octave.
pub(crate) const CENTS_AN_OCTAVE: f64 = CENTS_A_SEMITONE * SEMITONES_AN_OCTAVE;
/// Decibels as an amplitude, ten to the power of a twentieth of them: the base, and twenty decibels a tenfold; and
/// decibels as a power, ten a tenfold.
pub const DECIBEL_BASE: f64 = 10.0;
pub const DECIBELS_A_DECADE: f64 = 20.0;
#[cfg(any(test, feature = "testing"))]
pub(crate) const DECIBELS_A_POWER_DECADE: f64 = 10.0;

/// Decibels as an amplitude's gain.
pub fn decibel_gain(decibels: f64) -> f64 {
    DECIBEL_BASE.powf(decibels / DECIBELS_A_DECADE)
}

/// The quietest level a fade passes through, in decibels; a fade that reaches 0% stops to silence from there.
pub const QUIETEST_FADE_DECIBELS: f64 = -60.0;

/// A percent of full gain in decibels, no quieter than QUIETEST_FADE_DECIBELS.
pub fn fade_decibels(percent: Rational) -> f64 {
    let gain = percent.to_float() / PERCENT;
    if gain <= 0.0 {
        return QUIETEST_FADE_DECIBELS;
    }
    (DECIBELS_A_DECADE * gain.log10()).max(QUIETEST_FADE_DECIBELS)
}

/// A nanosecond's share of a second, and a millisecond's, and a millisecond's nanoseconds.
pub const NANOSECONDS_A_SECOND: f64 = 1e9;
pub const MILLISECONDS_A_SECOND: f64 = units::MILLISECONDS_A_SECOND as f64;
pub const NANOSECONDS_A_MILLISECOND: f64 = 1e6;
/// The xorshift's three shifts, Marsaglia's, which the backend's quick noises step by; the shift and the mantissa's bits
/// by which its state becomes a number from -1 to 1; and how a note's random number from -1 to 1 becomes the seed of a
/// noise of its own.
pub(crate) const XORSHIFT_SHIFTS: [u32; 3] = [13, 7, 17];
const SIGNED_SHIFT: u32 = 11;
const SIGNED_BITS: u32 = 52;
pub(crate) const NOISE_SEED_SCALE: f64 = 1e9;
/// How a Unipolar route of a source from -1 to 1 moves its destination from 0 to its amount: by half the amount, lifted
/// by half.
pub(crate) const UNIPOLAR_HALVING: f64 = 2.0;
/// Twice, in the two per-sample functions that scale a one-pole's noise by it.
pub(crate) const TWICE: f64 = 2.0;
/// Half, as a level or a place the sound code names: the middle of a cycle, of a knob's travel or of a mix.
pub(crate) const HALF: f64 = 0.5;
/// The power a value is raised to when squared, for its energy or to give a knob's top more of its range.
pub(crate) const SQUARED: i32 = 2;
/// A biquad's coefficients, three a side.
const COEFFICIENTS: usize = 3;
/// The golden ratio's bits, SplitMix64's step: every seeded source in the backend steps or mixes by it.
pub(crate) const GOLDEN_GAMMA: u64 = 0x9E37_79B9_7F4A_7C15;
/// SplitMix64's three shifts and two multipliers, and the shift and bits by which a draw's top 53 bits become a share
/// from 0 to 1.
pub(crate) const SPLITMIX_SHIFTS: [u32; 3] = [30, 27, 31];
pub(crate) const SPLITMIX_MULTIPLIERS: [u64; 2] = [0xBF58_476D_1CE4_E5B9, 0x94D0_49BB_1331_11EB];
pub(crate) const SPLITMIX_LAST: usize = 2;
pub(crate) const SHARE_SHIFT: u32 = 11;
pub(crate) const SHARE_BITS: u32 = 53;
/// The smallest uniform draw Box and Muller's transform takes the logarithm of, so that it never takes zero's.
const SMALLEST_DRAW: f64 = 1e-300;
/// The bits of a byte, which CRC-32 shifts through one at a time, and its reversed polynomial, zlib's.
const BITS_A_BYTE: usize = 8;
const CRC32_POLYNOMIAL: u32 = 0xEDB8_8320;

/// Below this a filter's state is flushed to zero, so that a decaying tail never falls into denormal numbers, which are slow.
pub(crate) const TINY: f64 = 1e-20;
/// The highest share of the sample rate a cutoff may reach.
pub const HIGHEST_SHARE: f64 = 0.45;
/// The lowest cutoff a filter or the ladder's converter reaches, the bottom of hearing.
pub(crate) const LOWEST_CUTOFF: f64 = 20.0;
/// A Fine setting's tenths of a cent.
pub(crate) const TENTHS_A_CENT: f64 = 10.0;
/// A uniform draw from -1 to 1 has a variance of a third, so the square root of three scales its spread to one.
pub(crate) const UNIFORM_VARIANCE_DIVISOR: f64 = 3.0;

/// One second-order section in transposed direct form II, its coefficients normalized so that a0 is 1.
#[derive(Clone, Copy, Debug, Default)]
pub struct Biquad {
    pub(crate) b0: f64,
    pub(crate) b1: f64,
    pub(crate) b2: f64,
    pub(crate) a1: f64,
    pub(crate) a2: f64,
    pub(crate) s1: f64,
    pub(crate) s2: f64,
}

impl Biquad {
    /// A section of its feedforward and feedback coefficients, divided through by the first feedback coefficient.
    pub fn new(b: [f64; COEFFICIENTS], a: [f64; COEFFICIENTS]) -> Biquad {
        Biquad {
            b0: b[0] / a[0],
            b1: b[1] / a[0],
            b2: b[COEFFICIENTS - 1] / a[0],
            a1: a[1] / a[0],
            a2: a[COEFFICIENTS - 1] / a[0],
            s1: 0.0,
            s2: 0.0,
        }
    }

    /// A low pass at a cutoff and Q, by the bilinear transform with its cutoff prewarped; Q of 1/√2 is Butterworth.
    pub fn low_pass(cutoff: f64, quality: f64, rate: f64) -> Biquad {
        let (cosine, alpha) = angle(cutoff, quality, rate);
        Biquad::new(
            [(1.0 - cosine) / 2.0, 1.0 - cosine, (1.0 - cosine) / 2.0],
            [1.0 + alpha, -2.0 * cosine, 1.0 - alpha],
        )
    }

    /// A first-order low pass at a cutoff, by the bilinear transform with its cutoff prewarped: one pole and a zero at
    /// the top of the band.
    pub(crate) fn first_order_low_pass(cutoff: f64, rate: f64) -> Biquad {
        let held = cutoff.clamp(1.0, HIGHEST_SHARE * rate);
        let gain = (std::f64::consts::PI * held / rate).tan();
        Biquad::new([gain, gain, 0.0], [1.0 + gain, gain - 1.0, 0.0])
    }

    /// A high pass at a cutoff and Q.
    pub fn high_pass(cutoff: f64, quality: f64, rate: f64) -> Biquad {
        let (cosine, alpha) = angle(cutoff, quality, rate);
        Biquad::new(
            [(1.0 + cosine) / 2.0, -(1.0 + cosine), (1.0 + cosine) / 2.0],
            [1.0 + alpha, -2.0 * cosine, 1.0 - alpha],
        )
    }

    /// A peak or dip of some decibels at a center, its width the center over its Q, flat far from it: the bilinear
    /// transform's peaking section (Bristow-Johnson, "Cookbook formulae for audio equalizer biquad filter coefficients").
    pub(crate) fn peaking(center: f64, quality: f64, decibels: f64, rate: f64) -> Biquad {
        let (cosine, alpha) = angle(center, quality, rate);
        let gain = DECIBEL_BASE.powf(decibels / (2.0 * DECIBELS_A_DECADE));
        Biquad::new(
            [1.0 + alpha * gain, -2.0 * cosine, 1.0 - alpha * gain],
            [1.0 + alpha / gain, -2.0 * cosine, 1.0 - alpha / gain],
        )
    }

    /// A shelf that turns the sound under a corner by some decibels, half of them at the corner, and is flat over it (the
    /// low shelf of the same formulae, at the steepest slope that has no bump).
    pub(crate) fn low_shelf(corner: f64, decibels: f64, rate: f64) -> Biquad {
        let (cosine, alpha) = angle(corner, BUTTERWORTH_Q, rate);
        shelf(cosine, alpha, decibels)
    }

    /// A shelf that turns the sound over a corner by some decibels, half of them at the corner, and is flat under it: the
    /// low shelf with its frequencies in the opposite order.
    pub(crate) fn high_shelf(corner: f64, decibels: f64, rate: f64) -> Biquad {
        let (cosine, alpha) = angle(corner, BUTTERWORTH_Q, rate);
        let low = shelf(-cosine, alpha, decibels);
        Biquad { b1: -low.b1, a1: -low.a1, ..low }
    }

    /// A band pass of unit gain at its center, its width the center over its Q.
    pub fn band_pass(center: f64, quality: f64, rate: f64) -> Biquad {
        let (cosine, alpha) = angle(center, quality, rate);
        Biquad::new([alpha, 0.0, -alpha], [1.0 + alpha, -2.0 * cosine, 1.0 - alpha])
    }

    /// One sample through the section.
    #[inline]
    pub fn process(&mut self, input: f64) -> f64 {
        let out = self.b0 * input + self.s1;
        self.s1 = self.b1 * input - self.a1 * out + self.s2;
        self.s2 = self.b2 * input - self.a2 * out;
        out
    }

    /// What the section does to a steady sine of a frequency.
    pub(crate) fn response(&self, hertz: f64, rate: f64) -> Response {
        let delay = response::sample_delay(hertz, rate);
        let forward = (delay * self.b2 + self.b1) * delay + self.b0;
        let back = (delay * self.a2 + self.a1) * delay + 1.0;
        forward / back
    }

    /// Flush a state too small to hear, and clear one not finite.
    #[inline]
    pub fn flush(&mut self) {
        self.s1 = flushed(self.s1);
        self.s2 = flushed(self.s2);
    }

    /// Back to rest.
    pub fn reset(&mut self) {
        self.s1 = 0.0;
        self.s2 = 0.0;
    }

    /// Go on from where another section's state stands, at this section's own coefficients.
    pub(crate) fn carry(&mut self, from: &Biquad) {
        self.s1 = from.s1;
        self.s2 = from.s2;
    }

    /// Whether it answers every sound as another does: the same coefficients.
    pub(crate) fn has_same_coefficients(&self, other: &Biquad) -> bool {
        let own = [self.b0, self.b1, self.b2, self.a1, self.a2];
        own == [other.b0, other.b1, other.b2, other.a1, other.a2]
    }
}

/// A low shelf of some decibels, from its corner's cosine and alpha.
fn shelf(cosine: f64, alpha: f64, decibels: f64) -> Biquad {
    let gain = DECIBEL_BASE.powf(decibels / (2.0 * DECIBELS_A_DECADE));
    let (more, less, turn) = (gain + 1.0, gain - 1.0, 2.0 * gain.sqrt() * alpha);
    let (forward, back) = (more - less * cosine, more + less * cosine);
    Biquad::new(
        [gain * (forward + turn), 2.0 * gain * (less - more * cosine), gain * (forward - turn)],
        [back + turn, -2.0 * (less + more * cosine), back - turn],
    )
}

/// A biquad's cosine of its frequency's angle a sample, and its alpha, the sine over twice its Q.
fn angle(frequency: f64, quality: f64, rate: f64) -> (f64, f64) {
    let frequency = frequency.clamp(1.0, HIGHEST_SHARE * rate);
    let w = TAU * frequency / rate;
    (w.cos(), w.sin() / (2.0 * quality))
}

/// A xorshift's next draw from -1 to 1, its state the caller's own, restarted from a seed of the caller's where it is
/// empty, since a xorshift's empty state never leaves itself.
#[inline]
pub(crate) fn signed_draw(state: &mut u64, restart: u64) -> f64 {
    if *state == 0 {
        *state = restart;
    }
    let [first, second, third] = XORSHIFT_SHIFTS;
    *state ^= *state << first;
    *state ^= *state >> second;
    *state ^= *state << third;
    (*state >> SIGNED_SHIFT) as f64 / (1u64 << SIGNED_BITS) as f64 - 1.0
}

/// A filter's state flushed to zero when too small to hear or not a number at all.
#[inline]
pub(crate) fn flushed(value: f64) -> f64 {
    if value.abs() >= TINY {
        value
    } else {
        0.0
    }
}

/// The Q of a second-order Butterworth section.
pub const BUTTERWORTH_Q: f64 = std::f64::consts::FRAC_1_SQRT_2;
/// The Qs of a fourth-order Butterworth's two sections.
pub const BUTTERWORTH_FOUR_Q: [f64; 2] = [0.541_196_100_146_197, 1.306_562_964_876_376_5];

/// A whole signal through a cascade of sections, from rest.
pub(crate) fn filtered(sections: &mut [Biquad], signal: &mut [f64]) {
    for section in sections.iter_mut() {
        section.reset();
        for sample in signal.iter_mut() {
            *sample = section.process(*sample);
        }
    }
}

/// A band pass as the drum recipes ask for it: two sections of a center and Q, steeper than one, as a fourth-order band
/// pass is.
pub(crate) fn band_pass_pair(center: f64, quality: f64, rate: f64) -> [Biquad; PAIR] {
    let section = Biquad::band_pass(center, quality * std::f64::consts::SQRT_2, rate);
    [section, section]
}

/// The instrument's seed a part is compiled with, before the instrument is seeded: it moves no draw.
pub(crate) const UNSEEDED: u64 = 0;

/// The seed of one play's or one export's sound, mixed into the seeds an instrument's and a note's random sources start
/// from, so that no two plays sound exactly alike. By default it mixes nothing in: the fixed seed the tests and the
/// export comparisons play from.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PlaySeed(u32);

impl PlaySeed {
    pub fn new(seed: u32) -> PlaySeed {
        PlaySeed(seed)
    }

    /// A seed of an instrument's or a note's own with this play's mixed in; each seed stays apart from every other.
    pub fn mixed(self, seed: u64) -> u64 {
        seed ^ u64::from(self.0)
    }
}

/// A seeded random source, splitmix64, giving uniform and normal numbers, the same every time for one seed.
#[derive(Clone)]
pub struct Random {
    state: u64,
    spare: Option<f64>,
}

impl Random {
    pub fn new(seed: u64) -> Random {
        Random { state: seed, spare: None }
    }

    pub(crate) fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(GOLDEN_GAMMA);
        let mut value = self.state;
        value = (value ^ (value >> SPLITMIX_SHIFTS[0])).wrapping_mul(SPLITMIX_MULTIPLIERS[0]);
        value = (value ^ (value >> SPLITMIX_SHIFTS[1])).wrapping_mul(SPLITMIX_MULTIPLIERS[1]);
        value ^ (value >> SPLITMIX_SHIFTS[SPLITMIX_LAST])
    }

    /// A uniform number from 0 up to 1.
    pub fn uniform(&mut self) -> f64 {
        (self.next_u64() >> SHARE_SHIFT) as f64 / (1u64 << SHARE_BITS) as f64
    }

    /// A uniform number between two bounds.
    pub fn between(&mut self, low: f64, high: f64) -> f64 {
        low + (high - low) * self.uniform()
    }

    /// A standard normal number, by Box and Muller's transform, two at a time.
    pub(crate) fn normal(&mut self) -> f64 {
        if let Some(spare) = self.spare.take() {
            return spare;
        }
        let first = self.uniform().max(SMALLEST_DRAW);
        let second = self.uniform();
        let radius = (-2.0 * first.ln()).sqrt();
        let angle = TAU * second;
        self.spare = Some(radius * angle.sin());
        radius * angle.cos()
    }
}

/// A sample as a whole number, for a format that takes no other: the nearest, of the so many steps that full scale is
/// divided into on each side of nothing, a sample half way between two going to the even one.
pub fn whole_sample(sample: f64, steps: f64) -> f64 {
    (sample * steps).round_ties_even()
}

/// The CRC-32 of some bytes, as zlib computes it, to seed a drum hit by what it is.
pub(crate) fn crc32(bytes: &[u8]) -> u32 {
    let mut crc = !0u32;
    for byte in bytes {
        crc ^= *byte as u32;
        for _ in 0..BITS_A_BYTE {
            let mask = (crc & 1).wrapping_neg();
            crc = (crc >> 1) ^ (CRC32_POLYNOMIAL & mask);
        }
    }
    !crc
}

/// The most frames a chunk of audio holds, which every buffer that a chunk fills is made for.
pub const MOST_FRAMES: usize = 8192;
/// The tempo a song is taken to play at until it says, in quarter notes a minute.
pub const FIRST_TEMPO: f64 = 120.0;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dsp::testing::{sine, HALF_SECOND, RATE, SECOND};

    #[test]
    fn a_butterworth_low_pass_halves_the_power_at_its_cutoff() {
        let (cutoff, near) = (1000.0, 0.01);
        let mut section = Biquad::low_pass(cutoff, BUTTERWORTH_Q, RATE);
        let mut peak: f64 = 0.0;
        for place in 0..SECOND {
            let out = section.process(sine(cutoff, 1.0, place));
            if place > HALF_SECOND {
                peak = peak.max(out.abs());
            }
        }
        assert!((peak - std::f64::consts::FRAC_1_SQRT_2).abs() < near);
    }

    #[test]
    fn crc32_matches_zlib() {
        let (check_input, check_value): (&[u8], u32) = (b"123456789", 0xCBF4_3926);
        assert_eq!(crc32(check_input), check_value);
    }
}
