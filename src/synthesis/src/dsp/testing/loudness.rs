// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! How loud a stereo sound is as the ear weighs it, in LUFS: its K-weighted, gated integrated loudness, as
//! Recommendation ITU-R BS.1770-4 defines it, and the K-weighted level of a stretch too short for its gates, such as one
//! drum's hit, whole or between two frequencies.
//!
//! The K weighting is two second-order sections: a high shelf of about +4 dB above 1.7 kHz, for the head, and a
//! high-pass at 38 Hz. The standard gives their coefficients at 48 kHz alone; here they are worked out at any rate from
//! the analog shelf and high-pass those coefficients come from, as Brecht De Man derives them ("Evaluation of
//! Implementations of the EBU R128 Loudness Measurement", AES Convention 145, 2018), which reproduces the standard's
//! 48 kHz coefficients. Blocks of 400 ms, a new one every 100 ms, are gated twice: at -70 LUFS, then at 10 LU under the
//! loudness of the blocks the first gate passed. A stretch's level is the standard's formula for one block, with the
//! stretch's own length in place of 400 ms and no gate.

use std::f64::consts::PI;
use std::ops::Range;

use crate::dsp::Biquad;

/// The shelf's corner in hertz, its gain in decibels, its Q and the share of its gain its band takes.
const SHELF_HERTZ: f64 = 1681.974450955533;
const SHELF_DECIBELS: f64 = 3.999843853973347;
const SHELF_Q: f64 = 0.7071752369554196;
const SHELF_BAND_POWER: f64 = 0.4996667741545416;
/// The high-pass's corner in hertz and its Q.
const HIGH_PASS_HERTZ: f64 = 38.13547087602444;
const HIGH_PASS_Q: f64 = 0.5003270373238773;
/// The offset the standard adds to a block's power in decibels, and the decibels of a power decade.
const LOUDNESS_OFFSET: f64 = -0.691;
const DECIBELS_A_POWER_DECADE: f64 = 10.0;
const DECIBELS_AN_AMPLITUDE_DECADE: f64 = 20.0;
const DECIBEL_BASE: f64 = 10.0;
/// A block's length and the step between blocks, in seconds; the absolute gate in LUFS and the relative gate in LU.
const BLOCK_SECONDS: f64 = 0.4;
const STEP_SECONDS: f64 = 0.1;
const ABSOLUTE_GATE: f64 = -70.0;
const RELATIVE_GATE: f64 = -10.0;
/// The loudness given to silence, under any gate.
const SILENCE: f64 = f64::NEG_INFINITY;
const STEREO: usize = 2;
/// The factor two the sections' middle coefficients carry.
const TWICE: f64 = 2.0;
/// The bottom of hearing, under which a cone's travel is no longer read as growing, and the Q of the corner there.
const LOWEST_TRAVEL_HERTZ: f64 = 20.0;
const TRAVEL_Q: f64 = std::f64::consts::FRAC_1_SQRT_2;
/// The Qs of the two sections of a fourth-order Butterworth filter, which each edge of a band is.
const BUTTERWORTH_QS: [f64; 2] = [0.541196100146197, 1.306562964876377];

/// The head's high shelf at a rate.
fn shelf(rate: f64) -> Biquad {
    let k = (PI * SHELF_HERTZ / rate).tan();
    let high = DECIBEL_BASE.powf(SHELF_DECIBELS / DECIBELS_AN_AMPLITUDE_DECADE);
    let band = high.powf(SHELF_BAND_POWER);
    let squared = k * k;
    Biquad::new(
        [
            high + band * k / SHELF_Q + squared,
            TWICE * (squared - high),
            high - band * k / SHELF_Q + squared,
        ],
        [1.0 + k / SHELF_Q + squared, TWICE * (squared - 1.0), 1.0 - k / SHELF_Q + squared],
    )
}

/// The high-pass at a rate, its feedforward the standard's own, unnormalized.
fn high_pass(rate: f64) -> Biquad {
    let k = (PI * HIGH_PASS_HERTZ / rate).tan();
    let (squared, norm) = (k * k, 1.0 + k / HIGH_PASS_Q + k * k);
    let feedback = [TWICE * (squared - 1.0) / norm, (1.0 - k / HIGH_PASS_Q + squared) / norm];
    Biquad::new([1.0, -TWICE, 1.0], [1.0, feedback[0], feedback[1]])
}

/// The edges of a band at a rate, none at 0 Hz and none over what the rate can hold.
fn band_edges(rate: f64, hertz: &Range<f64>) -> Vec<Biquad> {
    let mut edges = Vec::new();
    if hertz.start > 0.0 {
        edges.extend(BUTTERWORTH_QS.map(|quality| Biquad::high_pass(hertz.start, quality, rate)));
    }
    if hertz.end * TWICE < rate {
        edges.extend(BUTTERWORTH_QS.map(|quality| Biquad::low_pass(hertz.end, quality, rate)));
    }
    edges
}

/// The loudness of a mean square summed over the two sides, in LUFS.
pub fn lufs(power: f64) -> f64 {
    if power <= 0.0 {
        return SILENCE;
    }
    LOUDNESS_OFFSET + DECIBELS_A_POWER_DECADE * power.log10()
}

/// The weighted power a loudness in LUFS stands for.
pub fn power_at(loudness: f64) -> f64 {
    DECIBEL_BASE.powf((loudness - LOUDNESS_OFFSET) / DECIBELS_A_POWER_DECADE)
}

/// A stereo sound through the K weighting: how much sound has passed before each moment of it, from which any stretch's
/// power is read at once.
pub struct WeightedSound {
    rate: f64,
    /// The sum of both sides' squares before each frame, and after the last.
    sums: Vec<f64>,
}

impl WeightedSound {
    /// A sound, its samples left and right in turn, at a rate.
    pub fn new(samples: &[f64], rate: f64) -> WeightedSound {
        WeightedSound::from_sections(samples, rate, &[shelf(rate), high_pass(rate)])
    }

    /// What of a sound lies between two frequencies, each edge falling 24 dB an octave.
    pub fn from_band(samples: &[f64], rate: f64, hertz: Range<f64>) -> WeightedSound {
        let weighting = vec![shelf(rate), high_pass(rate)];
        let sections = [weighting, band_edges(rate, &hertz)].concat();
        WeightedSound::from_sections(samples, rate, &sections)
    }

    /// The same with no weighting for the ear, as a speaker is given it.
    pub fn from_flat_band(samples: &[f64], rate: f64, hertz: Range<f64>) -> WeightedSound {
        WeightedSound::from_sections(samples, rate, &band_edges(rate, &hertz))
    }

    /// How far a sound below a frequency moves a speaker's cone, which moves the further for the same power the lower
    /// the sound: each frequency's power over its square, down to 20 Hz, scaled so that a tone at the top has its own
    /// power.
    pub fn from_cone_travel(samples: &[f64], rate: f64, top_hertz: f64) -> WeightedSound {
        let mut travel = Biquad::band_pass(LOWEST_TRAVEL_HERTZ, TRAVEL_Q, rate);
        let scale = top_hertz * TRAVEL_Q / LOWEST_TRAVEL_HERTZ;
        travel.b0 *= scale;
        travel.b2 *= scale;
        let mut sections = band_edges(rate, &(0.0..top_hertz));
        sections.push(travel);
        WeightedSound::from_sections(samples, rate, &sections)
    }

    /// A sound through filters, each side from rest.
    fn from_sections(samples: &[f64], rate: f64, sections: &[Biquad]) -> WeightedSound {
        let mut sides = [sections.to_vec(), sections.to_vec()];
        let mut sum = 0.0;
        let mut sums = Vec::with_capacity(samples.len() / STEREO + 1);
        sums.push(sum);
        for frame in samples.as_chunks::<STEREO>().0 {
            for (side, sample) in sides.iter_mut().zip(frame) {
                let out = side.iter_mut().fold(*sample, |sample, section| section.process(sample));
                sum += out * out;
            }
            sums.push(sum);
        }
        WeightedSound { rate, sums }
    }

    /// How many frames the sound has.
    fn frames(&self) -> usize {
        self.sums.len() - 1
    }

    /// The mean square of the frames from one to another, summed over the two sides; what lies after the sound's end is
    /// silence.
    fn mean_square(&self, frames: Range<usize>) -> f64 {
        let passed = |frame: usize| self.sums[frame.min(self.frames())];
        (passed(frames.end) - passed(frames.start)) / frames.len().max(1) as f64
    }

    /// The frames of a stretch in seconds.
    fn frames_of(&self, seconds: &Range<f64>) -> Range<usize> {
        let frame = |seconds: f64| (seconds.max(0.0) * self.rate).round() as usize;
        frame(seconds.start)..frame(seconds.end)
    }

    /// The mean square of a stretch in seconds, summed over the two sides, with no gate; `lufs` says it in decibels.
    pub fn power(&self, seconds: &Range<f64>) -> f64 {
        self.mean_square(self.frames_of(seconds))
    }

    /// The gated loudness of a stretch in seconds, in LUFS; silence, or a stretch shorter than a block, is negative
    /// infinity.
    pub fn loudness(&self, seconds: &Range<f64>) -> f64 {
        self.loudness_over(&self.passed_blocks(seconds))
    }

    /// The loudness of some blocks together, in LUFS, such as those another sound's gates pass; what lies after the
    /// sound's end is silence.
    pub fn loudness_over(&self, blocks: &[Range<usize>]) -> f64 {
        let powers = blocks.iter().map(|block| self.mean_square(block.clone()));
        lufs(powers.sum::<f64>() / blocks.len().max(1) as f64)
    }

    /// The blocks of a stretch in seconds that both gates pass, each from its first frame to its end.
    pub fn passed_blocks(&self, seconds: &Range<f64>) -> Vec<Range<usize>> {
        let stretch = self.frames_of(seconds);
        self.gated(stretch.start..stretch.end.min(self.frames()))
    }

    /// The blocks of the frames from one to another that both gates pass.
    fn gated(&self, frames: Range<usize>) -> Vec<Range<usize>> {
        let frames_in = |seconds: f64| (seconds * self.rate) as usize;
        let (block, step) = (frames_in(BLOCK_SECONDS), frames_in(STEP_SECONDS));
        let mut blocks: Vec<Range<usize>> = frames
            .clone()
            .step_by(step)
            .map(|start| start..start + block)
            .take_while(|block| block.end <= frames.end)
            .collect();
        blocks.retain(|block| lufs(self.mean_square(block.clone())) > ABSOLUTE_GATE);
        let gate = self.loudness_over(&blocks) + RELATIVE_GATE;
        blocks.retain(|block| lufs(self.mean_square(block.clone())) > gate);
        blocks
    }
}

/// The integrated loudness of a stereo sound, its samples left and right in turn, at a rate, in LUFS; silence, or a
/// sound shorter than a block, is negative infinity.
pub fn integrated_loudness(samples: &[f64], rate: f64) -> f64 {
    let sound = WeightedSound::new(samples, rate);
    sound.loudness_over(&sound.gated(0..sound.frames()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dsp::testing::{sine, RATE, SECOND};

    /// How near its known loudness a sound must read, in LU, the tolerance the standard's own test material allows.
    const NEAR: f64 = 0.1;

    /// Recommendation ITU-R BS.1770-4, annex 1: 0 dB of full scale at 997 Hz on one channel reads -3.01.
    const STANDARD_HERTZ: f64 = 997.0;
    const STANDARD_LOUDNESS: f64 = -3.01;
    /// How much less half of the time reads, and the blocks a tone's gates pass where silence follows it: seven lie in
    /// the tone and three reach into the silence, three, two and one quarters of them sounding, a mean of 0.85 of its
    /// power. The seven silent blocks count for nothing.
    const HALF_THE_TIME: f64 = -3.01;
    const BLOCKS_INTO_SILENCE: f64 = -0.71;
    /// Stretches of a tone, in seconds: its middle under a block's length, and all of it with the silence after it.
    const UNDER_A_BLOCK: Range<f64> = 0.2..0.3;
    const TONE_AND_SILENCE: Range<f64> = 0.0..2.0;
    const SETTLED: Range<f64> = 0.2..1.0;
    /// A band, and the loudness a tone at full scale reads through it, by its frequency: about its own in the middle,
    /// where the weighting raises it by up to 4 dB, and little beyond the edges.
    const BAND: Range<f64> = 2000.0..5000.0;
    const READ_THROUGH_THE_BAND: [(f64, Range<f64>); 3] = [
        (3200.0, -1.0..1.5),
        (200.0, f64::NEG_INFINITY..-70.0),
        (12000.0, f64::NEG_INFINITY..-25.0),
    ];

    /// A travel's top far over the tones read, so that its edge leaves them whole; how many decibels further a tone
    /// travels than one an octave over it, 6 far over 20 Hz and less near it; and the travel of a 40 Hz tone against its
    /// power: 400 over 40 is ten, 20 dB, less 0.26 dB near the bottom.
    const TRAVEL_TOP: f64 = 400.0;
    const TRAVELS: [(f64, f64); 2] = [(80.0, 6.0), (40.0, 5.76)];
    const TRAVEL_TONE: f64 = 40.0;
    const TRAVEL_OVER_POWER: f64 = 19.74;

    /// A tone on the left side alone, silent for its second half.
    fn tone(hertz: f64, level: f64) -> Vec<f64> {
        let sample = |place: usize| if place < SECOND { sine(hertz, level, place) } else { 0.0 };
        (0..2 * SECOND).flat_map(|place| [sample(place), 0.0]).collect()
    }

    #[test]
    fn a_tone_at_full_scale_on_one_side_is_at_the_standards_loudness() {
        let sound = WeightedSound::new(&tone(STANDARD_HERTZ, 1.0), RATE);
        assert!((sound.loudness(&(0.0..1.0)) - STANDARD_LOUDNESS).abs() < NEAR);
        assert!((lufs(sound.power(&UNDER_A_BLOCK)) - STANDARD_LOUDNESS).abs() < NEAR);
    }

    #[test]
    fn the_gates_leave_out_silence_and_another_sounds_blocks_count_it() {
        let sound = WeightedSound::new(&tone(STANDARD_HERTZ, 1.0), RATE);
        let gated = sound.loudness(&TONE_AND_SILENCE);
        assert!((gated - STANDARD_LOUDNESS - BLOCKS_INTO_SILENCE).abs() < NEAR, "read {gated}");
        let through = sound.loudness_over(&[0..SECOND, SECOND..2 * SECOND]);
        assert!((through - STANDARD_LOUDNESS - HALF_THE_TIME).abs() < NEAR, "read {through}");
    }

    #[test]
    fn a_cone_travels_twice_as_far_for_a_tone_an_octave_lower() {
        let level = |hertz: f64| {
            let sound = WeightedSound::from_cone_travel(&tone(hertz, 1.0), RATE, TRAVEL_TOP);
            DECIBELS_A_POWER_DECADE * sound.power(&SETTLED).log10()
        };
        for (hertz, expected) in TRAVELS {
            let travel = level(hertz) - level(hertz * TWICE);
            assert!((travel - expected).abs() < NEAR, "{hertz} Hz travels {travel} dB further");
        }
        let whole = WeightedSound::from_flat_band(&tone(TRAVEL_TONE, 1.0), RATE, 0.0..RATE);
        let whole = DECIBELS_A_POWER_DECADE * whole.power(&SETTLED).log10();
        assert!((level(TRAVEL_TONE) - whole - TRAVEL_OVER_POWER).abs() < NEAR);
    }

    #[test]
    fn a_band_passes_what_lies_in_it_and_little_else() {
        for (hertz, expected) in READ_THROUGH_THE_BAND {
            let sound = WeightedSound::from_band(&tone(hertz, 1.0), RATE, BAND);
            let level = sound.loudness(&SETTLED);
            assert!(expected.contains(&level), "{hertz} Hz reads {level}");
        }
    }
}
