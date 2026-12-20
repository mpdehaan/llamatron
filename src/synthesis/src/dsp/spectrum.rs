// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! How much of a sound is stray: the share of a steady tone's energy that falls between its harmonics, where aliasing
//! folds partials back down, measured by a spectrum, for the tests that hold the built-in synths to sounding clean.

use rustfft::num_complex::Complex;
use rustfft::FftPlanner;

use super::{DECIBELS_A_POWER_DECADE, HALF, OCTAVE};

/// The smallest energy a ratio is taken of, so that silence divides by nothing.
const SMALLEST_ENERGY: f64 = 1e-30;

/// The bins either side of a harmonic counted as the harmonic's own.
const HARMONIC_WIDTH: usize = 2;

/// The spectrum of a sound's last second: its last `rate` samples, one bin a hertz.
fn last_second_spectrum(samples: &[f32], rate: usize) -> Vec<Complex<f64>> {
    let second = &samples[samples.len() - rate..];
    let mut bins: Vec<Complex<f64>> =
        second.iter().map(|sample| Complex::new(*sample as f64, 0.0)).collect();
    FftPlanner::new().plan_fft_forward(rate).process(&mut bins);
    bins
}

/// The stray energy of a second of a steady tone against its harmonics' energy, in decibels: the last `rate` samples
/// read with one bin a hertz, so that a whole-hertz fundamental's harmonics fall exactly on bins.
pub(crate) fn stray_decibels(samples: &[f32], rate: usize, fundamental: usize) -> f64 {
    stray_decibels_under(samples, rate, fundamental, rate / 2)
}

/// The stray energy under a frequency, as `stray_decibels` measures it, against all the harmonics' energy: what is
/// heard of the aliasing, leaving out what falls in the top octave's last few kilohertz.
pub(crate) fn stray_decibels_under(
    samples: &[f32],
    rate: usize,
    fundamental: usize,
    top_hertz: usize,
) -> f64 {
    let bins = last_second_spectrum(samples, rate);
    let mut harmonic = 0.0;
    let mut stray = 0.0;
    for (hertz, bin) in bins.iter().enumerate().take(rate / 2).skip(1) {
        let nearest = (hertz + fundamental / 2) / fundamental * fundamental;
        let energy = bin.norm_sqr();
        if nearest > 0 && hertz.abs_diff(nearest) <= HARMONIC_WIDTH {
            harmonic += energy;
        } else if hertz < top_hertz {
            stray += energy;
        }
    }
    DECIBELS_A_POWER_DECADE * (stray.max(SMALLEST_ENERGY) / harmonic.max(SMALLEST_ENERGY)).log10()
}

/// The energy of a sound below a frequency, its steady level left out, against all of it, in decibels: the sound read
/// whole, so that a tone of whole hertz over whole seconds falls exactly on its bins.
pub(crate) fn below_decibels(samples: &[f32], rate: usize, top_hertz: usize) -> f64 {
    let mut bins: Vec<Complex<f64>> =
        samples.iter().map(|sample| Complex::new(*sample as f64, 0.0)).collect();
    FftPlanner::new().plan_fft_forward(bins.len()).process(&mut bins);
    let bins_a_hertz = bins.len() / rate;
    let energy = |range: std::ops::Range<usize>| -> f64 {
        bins[range].iter().map(|bin| bin.norm_sqr()).sum()
    };
    let (below, whole) = (energy(1..top_hertz * bins_a_hertz), energy(1..bins.len() / 2));
    DECIBELS_A_POWER_DECADE * (below.max(SMALLEST_ENERGY) / whole.max(SMALLEST_ENERGY)).log10()
}

/// The level of one harmonic of a second of a steady tone against the fundamental's, in decibels, read as
/// `stray_decibels` reads the spectrum.
pub(crate) fn harmonic_decibels(
    samples: &[f32],
    rate: usize,
    fundamental: usize,
    harmonic: usize,
) -> f64 {
    let bins = last_second_spectrum(samples, rate);
    let energy_near = |hertz: usize| -> f64 {
        (hertz - HARMONIC_WIDTH..=hertz + HARMONIC_WIDTH).map(|bin| bins[bin].norm_sqr()).sum()
    };
    DECIBELS_A_POWER_DECADE
        * (energy_near(fundamental * harmonic).max(SMALLEST_ENERGY)
            / energy_near(fundamental).max(SMALLEST_ENERGY))
        .log10()
}

/// The lowest third-octave band's center in hertz, and how many bands reach up to the top of hearing.
const LOWEST_BAND_HERTZ: f64 = 63.0;
const BANDS: usize = 24;
const BANDS_AN_OCTAVE: f64 = 3.0;

/// The shape of a second of sound's spectrum: each third octave's energy from 63 Hz up, in decibels against the whole,
/// the last `rate` samples read through a raised-cosine window, one bin a hertz.
pub(crate) fn band_decibels(samples: &[f64], rate: usize) -> Vec<f64> {
    let second = &samples[samples.len() - rate..];
    let mut bins: Vec<Complex<f64>> = second
        .iter()
        .enumerate()
        .map(|(place, sample)| {
            let window = HALF - HALF * (std::f64::consts::TAU * place as f64 / rate as f64).cos();
            Complex::new(sample * window, 0.0)
        })
        .collect();
    FftPlanner::new().plan_fft_forward(rate).process(&mut bins);
    let whole: f64 = bins[1..rate / 2].iter().map(|bin| bin.norm_sqr()).sum();
    let edge = OCTAVE.powf(HALF / BANDS_AN_OCTAVE);
    (0..BANDS)
        .map(|band| {
            let center = LOWEST_BAND_HERTZ * OCTAVE.powf(band as f64 / BANDS_AN_OCTAVE);
            let (low, high) = ((center / edge) as usize, ((center * edge) as usize).min(rate / 2));
            let energy: f64 = bins[low..high].iter().map(|bin| bin.norm_sqr()).sum();
            DECIBELS_A_POWER_DECADE
                * (energy.max(SMALLEST_ENERGY) / whole.max(SMALLEST_ENERGY)).log10()
        })
        .collect()
}

/// The hertz either side of a harmonic counted as a short sound's own, a burst of tens of milliseconds spreading its
/// lines that wide.
const NEAR_HARMONIC_HERTZ: usize = 30;

/// The share of a short sound's energy within 30 Hz of the given harmonics of a fundamental: the sound read through a
/// raised-cosine window and padded to `rate` samples, one bin a hertz.
pub(crate) fn harmonic_share(
    samples: &[f64],
    rate: usize,
    fundamental: usize,
    harmonics: &[usize],
) -> f64 {
    let length = samples.len() as f64;
    let mut bins: Vec<Complex<f64>> = samples
        .iter()
        .enumerate()
        .map(|(place, sample)| {
            let window = HALF - HALF * (std::f64::consts::TAU * place as f64 / length).cos();
            Complex::new(sample * window, 0.0)
        })
        .chain(std::iter::repeat(Complex::new(0.0, 0.0)))
        .take(rate)
        .collect();
    FftPlanner::new().plan_fft_forward(rate).process(&mut bins);
    let whole: f64 = bins[1..rate / 2].iter().map(|bin| bin.norm_sqr()).sum();
    let near: f64 = harmonics
        .iter()
        .map(|harmonic| fundamental * harmonic)
        .map(|hertz| {
            bins[hertz - NEAR_HARMONIC_HERTZ..=hertz + NEAR_HARMONIC_HERTZ]
                .iter()
                .map(|bin| bin.norm_sqr())
                .sum::<f64>()
        })
        .sum();
    near / whole.max(SMALLEST_ENERGY)
}
