// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The limits a side of the program's sound is held to for a speaker's sake, and how each is measured, for the tests
//! of the output guard, of every part and of every example's export (QUALITY_RESEARCH.md, section 14).

use std::f64::consts::{PI, TAU};

use rustfft::num_complex::Complex;
use rustfft::FftPlanner;

use crate::dsp::{DECIBELS_A_DECADE, DECIBELS_A_POWER_DECADE, HALF, PERCENT};

/// The smallest energy a ratio is taken of, so that silence divides by nothing.
const SMALLEST_ENERGY: f64 = 1e-30;

/// The bins a raised-cosine window spreads the steady level over, the first two, which no band reads.
const STEADY_BINS: usize = 2;

/// Quieter than this, in dBFS, a sound is silence, whose share under 10 Hz means nothing.
const SILENT_DECIBELS: f64 = -100.0;

/// The steady level, as a share of full scale in percent, at most 0.1 %.
const MOST_STEADY_PERCENT: f64 = 0.1;
/// The energy under 10 Hz at least 50 dB under the whole (3651 A), read in windows a quarter of a window apart, so
/// that every moment is weighed within 1.4 dB of the most a window weighs it.
const SUBSONIC_HERTZ: f64 = 10.0;
const MOST_SUBSONIC_DECIBELS: f64 = -50.0;
const SUBSONIC_WINDOWS_APART: f64 = 0.25;
/// The loudest point between the samples, read four times as finely, at most -1 dB of full scale.
const MOST_TRUE_PEAK_DECIBELS: f64 = -1.0;
/// Under 100 Hz, no more than 10 s on end over -10 dBFS; over 8 kHz, no more than 10 s on end over -18 dBFS; over 20 kHz,
/// where nobody hears, always under -50 dBFS: each read in windows of 3 s, half a window apart.
const BASS_HERTZ: f64 = 100.0;
const LOUDEST_BASS_DECIBELS: f64 = -10.0;
const TREBLE_HERTZ: f64 = 8000.0;
const LOUDEST_TREBLE_DECIBELS: f64 = -18.0;
const MOST_SUSTAINED_SECONDS: f64 = 10.0;
const ULTRASONIC_HERTZ: f64 = 20000.0;
const MOST_ULTRASONIC_DECIBELS: f64 = -50.0;
const WINDOW_SECONDS: f64 = 3.0;
const BAND_WINDOWS_APART: f64 = HALF;
/// A tail falls at least 60 dB under the sound's loudest (the common measure of a reverb's tail), each level read over
/// 50 ms.
const MOST_TAIL_DECIBELS: f64 = -60.0;
const TAIL_WINDOW_SECONDS: f64 = 0.05;

/// The true peak's interpolation: four points between each pair of samples, from a windowed sinc of 48 taps a point.
const PHASES: usize = 4;
const TAPS_A_PHASE: usize = 48;
/// The four terms of the Blackman-Harris window the sinc is read through, each the weight of the cosine of its own
/// multiple of the angle.
const BLACKMAN_HARRIS: [f64; 4] = [0.35875, -0.48829, 0.14128, -0.01168];

/// One limit a side of the program's sound is held to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpeakerLimit {
    /// DC: the side's mean, in percent of full scale.
    SteadyLevel,
    /// Movement a cone follows and no one hears: the energy under 10 Hz against the whole, in decibels.
    Subsonic,
    /// The loudest point between the samples, in decibels of full scale.
    TruePeak,
    /// The seconds the bass under 100 Hz stays over -10 dBFS.
    SustainedBass,
    /// The seconds the treble over 8 kHz stays over -18 dBFS.
    SustainedTreble,
    /// The loudest level over 20 kHz in any window, in dBFS.
    Ultrasonic,
    /// A tail: the level of a side's last 50 ms against its loudest 50 ms, in decibels.
    Tail,
}

impl SpeakerLimit {
    /// The most a side may measure, in the limit's unit.
    pub fn most(self) -> f64 {
        match self {
            SpeakerLimit::SteadyLevel => MOST_STEADY_PERCENT,
            SpeakerLimit::Subsonic => MOST_SUBSONIC_DECIBELS,
            SpeakerLimit::TruePeak => MOST_TRUE_PEAK_DECIBELS,
            SpeakerLimit::SustainedBass | SpeakerLimit::SustainedTreble => MOST_SUSTAINED_SECONDS,
            SpeakerLimit::Ultrasonic => MOST_ULTRASONIC_DECIBELS,
            SpeakerLimit::Tail => MOST_TAIL_DECIBELS,
        }
    }

    /// What a side of a sound at a rate measures against the limit, in the limit's unit.
    pub fn measure(self, side: &[f32], rate: f64) -> f64 {
        match self {
            SpeakerLimit::SteadyLevel => steady_percent(side),
            SpeakerLimit::Subsonic => subsonic_decibels(side, rate),
            SpeakerLimit::TruePeak => level_decibels(true_peak(side)),
            SpeakerLimit::SustainedBass => seconds_over(
                &windowed_levels(side, rate, Band::Below(BASS_HERTZ), BAND_WINDOWS_APART),
                LOUDEST_BASS_DECIBELS,
            ),
            SpeakerLimit::SustainedTreble => seconds_over(
                &windowed_levels(side, rate, Band::Above(TREBLE_HERTZ), BAND_WINDOWS_APART),
                LOUDEST_TREBLE_DECIBELS,
            ),
            SpeakerLimit::Ultrasonic => {
                windowed_levels(side, rate, Band::Above(ULTRASONIC_HERTZ), BAND_WINDOWS_APART)
                    .into_iter()
                    .fold(f64::NEG_INFINITY, f64::max)
            }
            SpeakerLimit::Tail => tail_decibels(side, rate),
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

/// A side's energy under 10 Hz, its steady level left out, at its loudest against the whole at its loudest, in
/// decibels; silence has none. Each is read in windows of 3 s, a quarter of a window apart, over the side with half a
/// window of the silence it starts from before it, so that its first seconds stand at the middle of a window, weighed
/// as every other moment is: a note's start, where a filter or a high pass settles, is read as the steady sound is.
/// Its last seconds are left to fall away through the window, as the place where the reading stops and not where the
/// sound does.
fn subsonic_decibels(side: &[f32], rate: f64) -> f64 {
    let squares: f64 = side.iter().map(|sample| f64::from(*sample) * f64::from(*sample)).sum();
    let rms = (squares / side.len().max(1) as f64).sqrt();
    if level_decibels(rms) < SILENT_DECIBELS {
        return f64::NEG_INFINITY;
    }
    let silence_before = vec![0.0; (WINDOW_SECONDS * HALF * rate) as usize];
    let padded: Vec<f32> = [silence_before.as_slice(), side].concat();
    let loudest = |band: Band| {
        windowed_levels(&padded, rate, band, SUBSONIC_WINDOWS_APART)
            .into_iter()
            .fold(f64::NEG_INFINITY, f64::max)
    };
    loudest(Band::Below(SUBSONIC_HERTZ)) - loudest(Band::Above(0.0))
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
    FftPlanner::new().plan_fft_forward(bins.len()).process(&mut bins);
    let top = (top_hertz * length / rate) as usize;
    let energy = |range: std::ops::Range<usize>| -> f64 {
        bins[range].iter().map(|bin| bin.norm_sqr()).sum()
    };
    let (below, whole) = (energy(STEADY_BINS..top), energy(STEADY_BINS..bins.len() / 2));
    DECIBELS_A_POWER_DECADE * (below.max(SMALLEST_ENERGY) / whole.max(SMALLEST_ENERGY)).log10()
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

/// The loudest point of a side read four times as finely as its samples, as a share of full scale.
fn true_peak(side: &[f32]) -> f64 {
    let phases = interpolator();
    let sample_peak = side.iter().fold(0.0_f64, |most, sample| most.max(f64::from(sample.abs())));
    (TAPS_A_PHASE..side.len()).fold(sample_peak, |most, place| {
        phases.iter().fold(most, |most, taps| {
            let point: f64 = taps
                .iter()
                .enumerate()
                .map(|(step, tap)| f64::from(side[place - step]) * tap)
                .sum();
            most.max(point.abs())
        })
    })
}

/// A band of frequencies: those under a frequency, its steady level left out, or those over one.
#[derive(Clone, Copy)]
enum Band {
    Below(f64),
    Above(f64),
}

impl Band {
    /// Whether a frequency, not the steady level's, falls in the band.
    fn holds(self, hertz: f64) -> bool {
        match self {
            Band::Below(top) => hertz < top,
            Band::Above(bottom) => hertz > bottom,
        }
    }
}

/// The level of a band in each window of a side, in dBFS: windows of 3 s, a share of a window apart, each read through
/// a raised-cosine window, a short side read as one window padded with silence.
fn windowed_levels(side: &[f32], rate: f64, band: Band, apart: f64) -> Vec<f64> {
    let length = (WINDOW_SECONDS * rate) as usize;
    let hop = ((length as f64 * apart) as usize).max(1);
    let starts = (0..=side.len().saturating_sub(length)).step_by(hop);
    let shape: Vec<f64> =
        (0..length).map(|place| HALF - HALF * (TAU * place as f64 / length as f64).cos()).collect();
    let shape_power: f64 = shape.iter().map(|weight| weight * weight).sum();
    let mut planner = FftPlanner::new();
    let transform = planner.plan_fft_forward(length);
    starts
        .map(|start| {
            let mut bins: Vec<Complex<f64>> = (0..length)
                .map(|place| {
                    let sample = side.get(start + place).map_or(0.0, |sample| f64::from(*sample));
                    Complex::new(sample * shape[place], 0.0)
                })
                .collect();
            transform.process(&mut bins);
            let power: f64 = (STEADY_BINS..=length / 2)
                .filter(|bin| band.holds(*bin as f64 * rate / length as f64))
                .map(|bin| 2.0 * bins[bin].norm_sqr() / (length as f64 * shape_power))
                .sum();
            DECIBELS_A_POWER_DECADE * power.max(SMALLEST_ENERGY).log10()
        })
        .collect()
}

/// The longest the windows of a side stay over a level without a break, in seconds: a run of windows over it lasts
/// from the first one's start to the last one's end.
fn seconds_over(levels: &[f64], loudest: f64) -> f64 {
    let (longest, _) = levels.iter().fold((0_usize, 0_usize), |(longest, run), level| {
        let run = if *level > loudest { run + 1 } else { 0 };
        (longest.max(run), run)
    });
    match longest {
        0 => 0.0,
        windows => (windows - 1) as f64 * WINDOW_SECONDS * BAND_WINDOWS_APART + WINDOW_SECONDS,
    }
}

/// The level of a side's last 50 ms against its loudest 50 ms, in decibels; silence has no tail.
fn tail_decibels(side: &[f32], rate: f64) -> f64 {
    let window = ((TAIL_WINDOW_SECONDS * rate) as usize).clamp(1, side.len().max(1));
    let level = |samples: &[f32]| {
        let squares: f64 =
            samples.iter().map(|sample| f64::from(*sample) * f64::from(*sample)).sum();
        level_decibels((squares / samples.len().max(1) as f64).sqrt())
    };
    let loudest = side.chunks(window).map(level).fold(f64::NEG_INFINITY, f64::max);
    if loudest < SILENT_DECIBELS {
        return f64::NEG_INFINITY;
    }
    level(&side[side.len().saturating_sub(window)..]) - loudest
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dsp::testing::{sine, RATE, SECOND};
    use crate::dsp::{DECIBELS_A_DECADE, DECIBEL_BASE};

    /// A 1 kHz sine at half of full scale for a second, then falling 200 dB a second, ends far under its loudest,
    /// within the limit; held a second more at its level, it ends at its loudest, past it.
    #[test]
    fn a_tail_is_read_as_its_last_level_against_its_loudest() {
        let (tone, level, falling, near) = (1000.0, 0.5, 200.0, 0.1);
        let fall = |place: usize| {
            let after = place.saturating_sub(SECOND) as f64 / RATE;
            DECIBEL_BASE.powf(-falling * after / DECIBELS_A_DECADE)
        };
        let dying: Vec<f32> =
            (0..2 * SECOND).map(|place| (sine(tone, level, place) * fall(place)) as f32).collect();
        assert_eq!(SpeakerLimit::Tail.breach(&dying, RATE), None);
        let held: Vec<f32> = (0..2 * SECOND).map(|place| sine(tone, level, place) as f32).collect();
        assert!(SpeakerLimit::Tail.measure(&held, RATE).abs() < near);
        assert!(SpeakerLimit::Tail.breach(&held, RATE).is_some());
    }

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

    /// A 7 Hz sine under a 60 Hz one of the same level is half the whole, 3 dB under it, past the limit; silence has no
    /// share under 10 Hz.
    #[test]
    fn energy_under_ten_hertz_is_read_against_the_whole() {
        let (low, tone, level, near) = (7.0, 60.0, 0.25, 0.1);
        let both: Vec<f32> = (0..SECOND)
            .map(|place| (sine(low, level, place) + sine(tone, level, place)) as f32)
            .collect();
        let half_decibels = DECIBELS_A_POWER_DECADE * HALF.log10();
        assert!((SpeakerLimit::Subsonic.measure(&both, RATE) - half_decibels).abs() < near);
        assert!(SpeakerLimit::Subsonic.breach(&both, RATE).is_some());
        let silence = vec![0.0; SECOND];
        assert_eq!(SpeakerLimit::Subsonic.breach(&silence, RATE), None);
    }

    /// One cycle of 4 Hz in the first quarter second of a 60 Hz tone 10 s long, as a filter settling at a note's start
    /// gives, is read past the limit, and within 3 dB of the same cycle 5 s in.
    #[test]
    fn energy_under_ten_hertz_at_a_sounds_start_is_read_as_in_its_middle() {
        let (low, tone, level, bump_level) = (4.0, 60.0, 0.25, 0.05);
        let (seconds, middle_second, near) = (10, 5, 3.0);
        let middle = middle_second * SECOND;
        let cycle = (RATE / low) as usize;
        let with_bump = |from: usize| -> Vec<f32> {
            (0..seconds * SECOND)
                .map(|place| {
                    let bump = if (from..from + cycle).contains(&place) {
                        sine(low, bump_level, place - from)
                    } else {
                        0.0
                    };
                    (sine(tone, level, place) + bump) as f32
                })
                .collect()
        };
        let at_start = SpeakerLimit::Subsonic.measure(&with_bump(0), RATE);
        let in_middle = SpeakerLimit::Subsonic.measure(&with_bump(middle), RATE);
        assert!(at_start > SpeakerLimit::Subsonic.most(), "{at_start}");
        assert!((at_start - in_middle).abs() < near, "{at_start} against {in_middle}");
    }

    /// A 50 Hz sine at half of full scale, -9 dBFS, held for 15 s is bass over -10 dBFS for longer than 10 s, and a
    /// 21 kHz sine at a tenth of full scale held for 4 s reads -23 dBFS over 20 kHz, under the treble's -18 dBFS.
    #[test]
    fn bands_are_read_by_their_level_and_how_long_it_lasts() {
        let (bass, loud, seconds, high, quiet, near) = (50.0, 0.5, 15, 21000.0, 0.1, 0.5);
        let bright_seconds = 4;
        let held: Vec<f32> =
            (0..seconds * SECOND).map(|place| sine(bass, loud, place) as f32).collect();
        assert!(SpeakerLimit::SustainedBass.breach(&held, RATE).is_some());
        let bright: Vec<f32> =
            (0..bright_seconds * SECOND).map(|place| sine(high, quiet, place) as f32).collect();
        let sine_rms_decibels = level_decibels(quiet * HALF.sqrt());
        assert!((SpeakerLimit::Ultrasonic.measure(&bright, RATE) - sine_rms_decibels).abs() < near);
        assert_eq!(SpeakerLimit::SustainedTreble.breach(&bright, RATE), None);
    }
}
