// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The limits that the tests check a side of the program's sound against for a speaker's sake, and how each is measured
//! (QUALITY_RESEARCH.md, section 14).

use std::f64::consts::{PI, TAU};
use std::sync::{Arc, LazyLock, Mutex, PoisonError};

use rustfft::num_complex::Complex;
use rustfft::{Fft, FftDirection, FftPlanner};

use super::{loudest_of, BLACKMAN_HARRIS, SMALLEST_ENERGY};
use crate::dsp::{Biquad, BUTTERWORTH_Q, DECIBELS_A_DECADE, HALF, PERCENT};

/// The bins a raised-cosine window spreads the steady level over, the first two, which no band reads.
#[cfg(test)]
const STEADY_BINS: usize = 2;

/// Quieter than this, in dBFS, a sound is silence, whose share under 10 Hz means nothing.
const SILENT_DECIBELS: f64 = -100.0;

/// The steady level, as a share of full scale in percent, at most 0.1 %.
const MOST_STEADY_PERCENT: f64 = 0.1;
/// The movement under 10 Hz, which a cone follows and no one hears, takes a cone at most 1.5 dB further than the sound
/// over it does: read as a small closed box's cone moves, by its displacement function, a second-order low pass at its
/// resonance, level under it (R. H. Small, "Closed-Box Loudspeaker Systems, Part 1: Analysis", Journal of the Audio
/// Engineering Society 20, 1972).
const SUBSONIC_HERTZ: f64 = 10.0;
const MOST_SUBSONIC_DECIBELS: f64 = 1.5;
const CONE_RESONANCE_HERTZ: f64 = 60.0;
/// The loudest point between the samples, read four times as finely, at most -4 dB of full scale: 2 dB over the output's
/// loudest sample.
const MOST_TRUE_PEAK_DECIBELS: f64 = -4.0;

/// The true peak's interpolation: four points between each pair of samples, from a windowed sinc of 48 taps a point.
const PHASES: usize = 4;
const TAPS_A_PHASE: usize = 48;

/// One limit a side of the program's sound is held to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpeakerLimit {
    /// DC: the side's mean, in percent of full scale.
    SteadyLevel,
    /// Movement a cone follows and no one hears: how much further what is under 10 Hz takes it, in decibels.
    Subsonic,
    /// The loudest point between the samples, in decibels of full scale.
    TruePeak,
}

impl SpeakerLimit {
    /// The most a side may measure, in the limit's unit.
    pub fn most(self) -> f64 {
        match self {
            SpeakerLimit::SteadyLevel => MOST_STEADY_PERCENT,
            SpeakerLimit::Subsonic => MOST_SUBSONIC_DECIBELS,
            SpeakerLimit::TruePeak => MOST_TRUE_PEAK_DECIBELS,
        }
    }

    /// What a side of a sound at a rate measures against the limit, in the limit's unit.
    pub fn measure(self, side: &[f32], rate: f64) -> f64 {
        match self {
            SpeakerLimit::SteadyLevel => steady_percent(side),
            SpeakerLimit::Subsonic => subsonic_decibels(side, rate),
            SpeakerLimit::TruePeak => level_decibels(true_peak(side)),
        }
    }

    /// What a side measures past the limit; None where it keeps to it.
    pub fn breach(self, side: &[f32], rate: f64) -> Option<SpeakerBreach> {
        let measured = self.measure(side, rate);
        (measured > self.most()).then_some(SpeakerBreach {
            limit: self,
            measured,
            most: self.most(),
        })
    }
}

/// A limit a side of a sound went past: the limit, what the side measured, and the most it may.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpeakerBreach {
    pub limit: SpeakerLimit,
    pub measured: f64,
    pub most: f64,
}

/// A side's mean, in percent of full scale.
fn steady_percent(side: &[f32]) -> f64 {
    let sum: f64 = side.iter().map(|sample| f64::from(*sample)).sum();
    PERCENT * (sum / side.len().max(1) as f64).abs()
}

/// How much further a side moves a cone than the same side with everything under 10 Hz taken out does, each at its
/// furthest, in decibels; silence moves nothing.
fn subsonic_decibels(side: &[f32], rate: f64) -> f64 {
    let squares: f64 = side.iter().map(|sample| f64::from(*sample) * f64::from(*sample)).sum();
    let rms = (squares / side.len().max(1) as f64).sqrt();
    if level_decibels(rms) < SILENT_DECIBELS {
        return f64::NEG_INFINITY;
    }
    let whole: Vec<f64> = side.iter().map(|sample| f64::from(*sample)).collect();
    let heard = without_below(&whole, rate, SUBSONIC_HERTZ);
    level_decibels(cone_travel(&whole, rate)) - level_decibels(cone_travel(&heard, rate))
}

/// The furthest a side moves a small closed box's cone, as a share of what full scale under its resonance does.
fn cone_travel(side: &[f64], rate: f64) -> f64 {
    let mut cone = Biquad::low_pass(CONE_RESONANCE_HERTZ, BUTTERWORTH_Q, rate);
    side.iter().fold(0.0, |most: f64, sample| most.max(cone.process(*sample).abs()))
}

/// The planner of every Fourier transform the limits are read with, which caches each that it plans.
static PLANNER: LazyLock<Mutex<FftPlanner<f64>>> = LazyLock::new(|| Mutex::new(FftPlanner::new()));

/// The Fourier transform of a length in a direction, planned the first time and shared from then on.
fn transform(length: usize, direction: FftDirection) -> Arc<dyn Fft<f64>> {
    PLANNER.lock().unwrap_or_else(PoisonError::into_inner).plan_fft(length, direction)
}

/// A side with every frequency under one taken out and the timing of the others left alone, which no filter that runs as
/// the sound plays does: read with a second of silence after it, so that its end does not run into its start.
fn without_below(side: &[f64], rate: f64, bottom_hertz: f64) -> Vec<f64> {
    let length = (side.len() + rate as usize).next_power_of_two();
    let mut bins: Vec<Complex<f64>> = (0..length)
        .map(|place| Complex::new(side.get(place).copied().unwrap_or_default(), 0.0))
        .collect();
    transform(length, FftDirection::Forward).process(&mut bins);
    let is_below =
        |bin: usize| (bin.min(length - bin) as f64) * rate / (length as f64) < bottom_hertz;
    for (bin, value) in bins.iter_mut().enumerate() {
        if is_below(bin) {
            *value = Complex::default();
        }
    }
    transform(length, FftDirection::Inverse).process(&mut bins);
    bins[..side.len()].iter().map(|value| value.re / length as f64).collect()
}

/// The energy of a sound below a frequency, its steady level left out, against all of it, in decibels: the sound read
/// whole through a raised-cosine window, so that neither its first sample nor its last, where it starts and stops
/// abruptly, spreads energy over the low bins that the sound does not hold: for a stretch cut from a settled sound,
/// whose cut edges are not the sound's, as a filter's tests read it.
#[cfg(test)]
pub(crate) fn below_decibels(samples: &[f32], rate: f64, top_hertz: f64) -> f64 {
    let length = samples.len() as f64;
    let mut bins: Vec<Complex<f64>> = samples
        .iter()
        .enumerate()
        .map(|(place, sample)| {
            let window = HALF - HALF * (TAU * place as f64 / length).cos();
            Complex::new(f64::from(*sample) * window, 0.0)
        })
        .collect();
    transform(bins.len(), FftDirection::Forward).process(&mut bins);
    let top = (top_hertz * length / rate) as usize;
    let energy = |range: std::ops::Range<usize>| -> f64 {
        bins[range].iter().map(|bin| bin.norm_sqr()).sum()
    };
    let (below, whole) = (energy(STEADY_BINS..top), energy(STEADY_BINS..bins.len() / 2));
    crate::dsp::DECIBELS_A_POWER_DECADE
        * (below.max(SMALLEST_ENERGY) / whole.max(SMALLEST_ENERGY)).log10()
}

/// A level as a share of full scale, in decibels.
fn level_decibels(level: f64) -> f64 {
    DECIBELS_A_DECADE * level.max(SMALLEST_ENERGY).log10()
}

/// The true peak's interpolator: each of its points between two samples, a windowed sinc's taps.
fn interpolator() -> Vec<Vec<f64>> {
    let length = PHASES * TAPS_A_PHASE;
    let center = length as f64 * HALF;
    let tap = |place: usize| {
        let time = (place as f64 - center) / PHASES as f64;
        let sinc = if time == 0.0 { 1.0 } else { (PI * time).sin() / (PI * time) };
        let angle = TAU * place as f64 / length as f64;
        let window: f64 = BLACKMAN_HARRIS
            .iter()
            .enumerate()
            .map(|(multiple, weight)| weight * (multiple as f64 * angle).cos())
            .sum();
        sinc * window
    };
    let taps: Vec<f64> = (0..length).map(tap).collect();
    (0..PHASES)
        .map(|phase| (0..TAPS_A_PHASE).map(|step| taps[step * PHASES + phase]).collect())
        .collect()
}

/// The loudest point of a side read four times as finely as its samples, as a share of full scale. A point is at most
/// the loudest sample it is read from times the sum of its taps without their signs, so that points are worked out only
/// where that is over the loudest point found so far.
fn true_peak(side: &[f32]) -> f64 {
    let side: Vec<f64> = side.iter().map(|sample| f64::from(*sample)).collect();
    let block_peaks: Vec<f64> = side.chunks(TAPS_A_PHASE).map(loudest_of).collect();
    let phases = interpolator();
    let tap_sums = phases.iter().map(|taps| taps.iter().map(|tap| tap.abs()).sum::<f64>());
    let largest_sum = tap_sums.fold(0.0, f64::max);
    (TAPS_A_PHASE..side.len()).fold(loudest_of(&block_peaks), |most, place| {
        let block = place / TAPS_A_PHASE;
        if loudest_of(&block_peaks[block - 1..=block]) * largest_sum <= most {
            return most;
        }
        let read = &side[place + 1 - TAPS_A_PHASE..=place];
        phases.iter().fold(most, |most, taps| {
            let point: f64 = taps.iter().zip(read.iter().rev()).map(|(tap, each)| each * tap).sum();
            most.max(point.abs())
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dsp::testing::{sine, RATE, SECOND, TWO_SECONDS};

    /// A sine at a level reads its own level as its true peak, and a sine at a quarter of the rate, sampled 45 degrees
    /// off its crests, reads 3 dB over its loudest sample.
    #[test]
    fn a_true_peak_reads_the_crest_between_the_samples() {
        let (level, quarters, near) = (0.5, 4.0, 0.05);
        let (quarter_rate, eighth_turn) = (RATE / quarters, PI / quarters);
        let between: Vec<f32> = (0..SECOND)
            .map(|place| {
                (level * (TAU * quarter_rate * place as f64 / RATE + eighth_turn).sin()) as f32
            })
            .collect();
        let sample_peak = between.iter().fold(0.0_f32, |most, sample| most.max(sample.abs()));
        let read = SpeakerLimit::TruePeak.measure(&between, RATE);
        assert!((read - level_decibels(level)).abs() < near, "{read}");
        let crest_between = -level_decibels(HALF.sqrt());
        assert!(read - level_decibels(f64::from(sample_peak)) > crest_between - near, "{read}");
    }

    /// Swelling and falling away with a 60 Hz sine, a 7 Hz one of a twentieth of its level moves the cone 0.6 dB further,
    /// within the limit; one half as loud moves it past the limit; silence moves nothing.
    #[test]
    fn movement_under_ten_hertz_is_read_by_how_much_further_it_takes_a_cone() {
        let (low, tone, level, twentieth) = (7.0, 60.0, 0.25, 0.05);
        let length = 2 * TWO_SECONDS;
        let moved = |low_level: f64| -> Vec<f32> {
            (0..length)
                .map(|place| {
                    let swell = HALF - HALF * (TAU * place as f64 / length as f64).cos();
                    (swell * (sine(low, low_level, place) + sine(tone, level, place))) as f32
                })
                .collect()
        };
        let little = SpeakerLimit::Subsonic.measure(&moved(twentieth * level), RATE);
        let near = 0.2;
        let at_resonance = HALF.sqrt();
        let further = level_decibels((at_resonance + twentieth) / at_resonance);
        assert!((little - further).abs() < near, "{little} against {further}");
        assert_eq!(SpeakerLimit::Subsonic.breach(&moved(twentieth * level), RATE), None);
        assert!(SpeakerLimit::Subsonic.breach(&moved(HALF * level), RATE).is_some());
        assert_eq!(SpeakerLimit::Subsonic.breach(&vec![0.0; SECOND], RATE), None);
    }
}
