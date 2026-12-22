// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The wavetables the built-in instruments read: one cycle of each waveform, band-limited for each octave, so that a note
//! never holds a harmonic above half the sample rate.
//!
//! A table is `TABLE_SIZE` samples, a power of two, so that a read position wraps with a mask. Each waveform has a table
//! for each octave band, holding its harmonics up to the highest that stays under half the sample rate at the band's top
//! note; a note reads the table of its octave. Built when an instrument is compiled, never while playing.

use std::f64::consts::TAU;
use std::sync::Arc;

use rustfft::num_complex::Complex;
use rustfft::FftPlanner;

use crate::constants::spec;
use crate::dsp::blep::TRIANGLE_SLOPE;
use crate::dsp::{HALF, OCTAVE};

/// The smallest peak a table is scaled from.
pub(crate) const SMALLEST_PEAK: f64 = 1e-9;
/// The ratio an octave band's top doubles by, and the share of the rate where hearing's top, Nyquist's, stands.
const NYQUIST_DIVISOR: f64 = 2.0;
/// The chip's pulse of eight steps; and its wave memory of 32 steps of four bits, their middle seven and a half.
const PULSE_STEPS: usize = 8;
const PULSE_STEPS_SHARE: f64 = 8.0;
const WAVE_STEPS: usize = 32;
const WAVE_STEPS_SHARE: f64 = 32.0;
const FOUR_BIT_MIDDLE: f64 = 7.5;
const SECOND: f64 = 2.0;
const THIRD: f64 = 3.0;
const ORGAN_SECOND: f64 = 0.5;
const ORGAN_THIRD: f64 = 0.33;
const ORGAN_PEAK: f64 = 1.5;

pub(crate) const TABLE_SIZE: usize = 2048;
pub(crate) const TABLE_MASK: usize = TABLE_SIZE - 1;
/// The lowest note a band serves, as a frequency, and how many octave bands there are above it.
pub(crate) const LOWEST_FREQUENCY: f64 = 8.0;
pub(crate) const OCTAVE_BANDS: usize = 12;

/// One waveform's tables, a band each, lowest first.
pub(crate) type Tables = Arc<Vec<Vec<f32>>>;

/// The waveforms a table can hold.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Waveform {
    Sine,
    Saw,
    Pulse,
    Square,
    Triangle,
}

/// The harmonics of one cycle, measured by one transform, its average left out.
pub(crate) struct CycleSpectrum {
    planner: FftPlanner<f64>,
    harmonics: Vec<Complex<f64>>,
}

impl CycleSpectrum {
    pub(crate) fn new(cycle: &[f64]) -> CycleSpectrum {
        let mut planner = FftPlanner::new();
        let repeat = TABLE_SIZE / cycle.len();
        let mut harmonics: Vec<Complex<f64>> = cycle
            .iter()
            .flat_map(|step| std::iter::repeat_n(Complex::new(*step, 0.0), repeat))
            .collect();
        planner.plan_fft_forward(TABLE_SIZE).process(&mut harmonics);
        CycleSpectrum { planner, harmonics }
    }

    /// The cycle with only the harmonics that stay under a limit when it plays at a frequency, its first at least.
    pub(crate) fn table_below(&mut self, limit: f64, frequency: f64) -> Vec<f64> {
        let highest = ((limit / frequency) as usize).clamp(1, TABLE_SIZE / 2 - 1);
        // The full Hermitian spectrum, so that a complex inverse transform gives the real signal numpy's irfft gives.
        let mut full = vec![Complex::new(0.0, 0.0); TABLE_SIZE];
        for bin in 1..=highest {
            full[bin] = self.harmonics[bin];
            full[TABLE_SIZE - bin] = self.harmonics[bin].conj();
        }
        self.planner.plan_fft_inverse(TABLE_SIZE).process(&mut full);
        full.iter().map(|value| value.re / TABLE_SIZE as f64).collect()
    }
}

/// The octave band a frequency reads its table from.
pub(crate) fn band_of(frequency: f64) -> usize {
    if frequency <= LOWEST_FREQUENCY {
        return 0;
    }
    ((frequency / LOWEST_FREQUENCY).log2() as usize).min(OCTAVE_BANDS - 1)
}

/// The tables of any one cycle, such as a chip's 32 steps of drawn wave: each band holds the harmonics under half the
/// rate, so that a stepped wave has its steps up to where they would alias, and no further, and peaks at one.
pub(crate) fn cycle_tables(cycle: &[f64], rate: f64) -> Tables {
    let mut spectrum = CycleSpectrum::new(cycle);
    let band_table = |band: usize| {
        let top = LOWEST_FREQUENCY * OCTAVE.powi(band as i32 + 1);
        let table = spectrum.table_below(rate / NYQUIST_DIVISOR, top);
        let peak = table.iter().fold(SMALLEST_PEAK, |most, sample| most.max(sample.abs()));
        table.iter().map(|sample| (sample / peak) as f32).collect()
    };
    Arc::new((0..OCTAVE_BANDS).map(band_table).collect())
}

/// One cycle of a chip's pulse of a duty, the share of its eight steps it is high.
pub(crate) fn duty_cycle(duty: f64) -> Vec<f64> {
    let high = (duty * PULSE_STEPS_SHARE).round() as usize;
    (0..PULSE_STEPS).map(|step| if step < high { 1.0 } else { -1.0 }).collect()
}

/// The 32 steps of four bits a drawn wave of a shape holds, 0 to 15, as the chip's wave memory holds them.
fn drawn(function: fn(f64) -> f64) -> Vec<f64> {
    (0..WAVE_STEPS)
        .map(|place| ((function(place as f64 / WAVE_STEPS_SHARE) + 1.0) * FOUR_BIT_MIDDLE).round())
        .collect()
}

/// One cycle of a drawn wave of 32 steps of four bits, by its shape's name; a triangle for a name it does not know.
pub(crate) fn drawn_cycle(shape: &str) -> Vec<f64> {
    let steps = match shape {
        spec::SAW => drawn(|x| (x - HALF) / HALF),
        spec::SQUARE => drawn(|x| if x < HALF { 1.0 } else { -1.0 }),
        spec::SINE => drawn(|x| (TAU * x).sin()),
        spec::ORGAN => drawn(|x| {
            ((TAU * x).sin()
                + ORGAN_SECOND * (SECOND * TAU * x).sin()
                + ORGAN_THIRD * (THIRD * TAU * x).sin())
                / ORGAN_PEAK
        }),
        _ => drawn(|x| 1.0 - TRIANGLE_SLOPE * (x - HALF).abs()),
    };
    steps.iter().map(|step| step / FOUR_BIT_MIDDLE - 1.0).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A cycle's tables, one an octave band, peak at one.
    #[test]
    fn a_table_peaks_at_one() {
        let (rate, steps, high_steps, tolerance) = (44100.0, 32, 16, 1e-6);
        let cycle: Vec<f64> =
            (0..steps).map(|step| if step < high_steps { 1.0 } else { -1.0 }).collect();
        let tables = cycle_tables(&cycle, rate);
        assert_eq!(tables.len(), OCTAVE_BANDS);
        let peak = tables[0].iter().fold(0.0_f32, |most, sample| most.max(sample.abs()));
        assert!((peak - 1.0).abs() < tolerance);
    }
}
