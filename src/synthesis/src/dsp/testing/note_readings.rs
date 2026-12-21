// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What one played note's spectrum reads, for the test of every engine's every note: its tuning against where its
//! frequency belongs, the energy folded back under it, and its strongest frequency.

use std::f64::consts::TAU;

use rustfft::num_complex::Complex;
use rustfft::FftPlanner;

use super::{BLACKMAN_HARRIS, SMALLEST_ENERGY};
use crate::dsp::DECIBELS_A_POWER_DECADE;

/// The points the read samples are padded to, so that a peak's frequency is read finely.
const PADDED_POINTS: usize = 1 << 16;
/// A Blackman-Harris window's peak spreads over four bins of the samples read on either side of its frequency.
const WINDOW_SPREAD_BINS: f64 = 4.0;
/// A note's tuning is read from the strongest of its first four harmonics within 25 cents of where it belongs.
const HARMONICS_READ: usize = 4;
const SEARCH_CENTS: f64 = 25.0;
const CENTS_AN_OCTAVE: f64 = 1200.0;
const OCTAVE: f64 = 2.0;
/// The energy folded under a note is read from 20 Hz to four fifths of its frequency, more than a fiftieth of it and
/// the window's spread away from every multiple of a half, a third and a quarter of it, which a sub-oscillator or an
/// interval puts there; under 500 Hz a note leaves too little room under it.
const LOWEST_READ_HERTZ: f64 = 20.0;
const FOLDED_TOP_SHARE: f64 = 0.8;
const SPREAD_SHARE: f64 = 0.02;
const SUBHARMONIC_DIVISORS: std::ops::RangeInclusive<usize> = 2..=4;
const FOLDED_FROM_HERTZ: f64 = 500.0;
/// A parabola's vertex lies half the difference of its outer points over its curvature from its middle point.
const VERTEX_SHARE: f64 = 0.5;

/// The power spectrum of a note's samples, by bin, and how wide a bin is and how wide a bin of the samples read is, in
/// hertz.
pub struct NoteSpectrum {
    powers: Vec<f64>,
    bin_hertz: f64,
    read_bin_hertz: f64,
}

impl NoteSpectrum {
    /// The spectrum of samples played at a rate, read through a Blackman-Harris window and padded.
    pub fn new(samples: &[f32], rate: f64) -> NoteSpectrum {
        let length = samples.len() as f64;
        let mut bins = vec![Complex::new(0.0, 0.0); PADDED_POINTS.max(samples.len())];
        for (place, sample) in samples.iter().enumerate() {
            let angle = TAU * place as f64 / length;
            let window: f64 = BLACKMAN_HARRIS
                .iter()
                .enumerate()
                .map(|(multiple, weight)| weight * (multiple as f64 * angle).cos())
                .sum();
            bins[place] = Complex::new(f64::from(*sample) * window, 0.0);
        }
        let points = bins.len();
        FftPlanner::new().plan_fft_forward(points).process(&mut bins);
        NoteSpectrum {
            powers: bins[..points / 2].iter().map(Complex::norm_sqr).collect(),
            bin_hertz: rate / points as f64,
            read_bin_hertz: rate / length,
        }
    }

    /// How far the note stands from where a frequency belongs, in cents: the strongest peak within 25 cents of one of
    /// the first four harmonics, its frequency read by a parabola through its bin and its two neighbors; None where
    /// none of them peaks there.
    pub fn cents_from(&self, hertz: f64) -> Option<f64> {
        (1..=HARMONICS_READ)
            .filter_map(|harmonic| self.harmonic_peak(hertz * harmonic as f64))
            .max_by(|one, other| one.0.total_cmp(&other.0))
            .map(|(_, cents)| cents)
    }

    /// The strongest peak within 25 cents of where a harmonic belongs: its power, and how far it stands from there
    /// in cents; None where nothing peaks there, or the harmonic lies past the spectrum's top.
    fn harmonic_peak(&self, target: f64) -> Option<(f64, f64)> {
        let reach = OCTAVE.powf(SEARCH_CENTS / CENTS_AN_OCTAVE);
        let top = self.powers.len() - 1;
        if target * reach / self.bin_hertz >= top as f64 {
            return None;
        }
        let low = ((target / reach / self.bin_hertz) as usize).max(1);
        let high = ((target * reach / self.bin_hertz) as usize + 1).min(top);
        let peak =
            (low..high).max_by(|one, other| self.powers[*one].total_cmp(&self.powers[*other]))?;
        let found = self.peak_hertz(peak)?;
        Some((self.powers[peak], CENTS_AN_OCTAVE * (found / target).log2()))
    }

    /// The frequency of a bin that stands over both its neighbors, read by a parabola through the three; None where it
    /// does not.
    fn peak_hertz(&self, bin: usize) -> Option<f64> {
        let [before, at, after] = [bin - 1, bin, bin + 1].map(|place| self.powers[place].sqrt());
        if at <= before || at <= after {
            return None;
        }
        let shift = VERTEX_SHARE * (before - after) / (before - 2.0 * at + after);
        Some((bin as f64 + shift) * self.bin_hertz)
    }

    /// The energy under a note of a frequency, where a harmonic over half the rate folds back and none of the note's
    /// own partials, detuned or not, falls, against the whole, in decibels: from 20 Hz to four fifths of the note, away
    /// from the multiples of a half, a third and a quarter of it. None for a note under 500 Hz.
    pub fn folded_decibels(&self, hertz: f64) -> Option<f64> {
        if hertz < FOLDED_FROM_HERTZ {
            return None;
        }
        let window_spread = WINDOW_SPREAD_BINS * self.read_bin_hertz;
        let spread = (hertz * SPREAD_SHARE).max(window_spread) + window_spread;
        let is_subharmonic = |at: f64| {
            SUBHARMONIC_DIVISORS.into_iter().any(|divisor| {
                let base = hertz / divisor as f64;
                (at - (at / base).round().max(1.0) * base).abs() <= spread
            })
        };
        let folded: f64 = self
            .powers
            .iter()
            .enumerate()
            .filter(|(bin, _)| {
                let at = *bin as f64 * self.bin_hertz;
                at > LOWEST_READ_HERTZ && at < hertz * FOLDED_TOP_SHARE && !is_subharmonic(at)
            })
            .map(|(_, power)| power)
            .sum();
        Some(DECIBELS_A_POWER_DECADE * (folded.max(SMALLEST_ENERGY) / self.whole()).log10())
    }

    /// The frequency of the strongest bin, its steady level left out, in hertz.
    pub fn strongest_hertz(&self) -> f64 {
        let lowest = (LOWEST_READ_HERTZ / self.bin_hertz) as usize;
        let strongest = (lowest..self.powers.len())
            .max_by(|one, other| self.powers[*one].total_cmp(&self.powers[*other]))
            .unwrap_or(lowest);
        strongest as f64 * self.bin_hertz
    }

    /// The whole energy, its steady level left out.
    fn whole(&self) -> f64 {
        self.powers[1..].iter().sum::<f64>().max(SMALLEST_ENERGY)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dsp::testing::{sine, RATE};
    use crate::dsp::{DECIBELS_A_DECADE, DECIBEL_BASE};

    /// The samples a note is read over in the tests: about a sixth of a second.
    const READ: usize = 8192;

    /// A sine 10 cents over A 440 reads 10 cents from 440 Hz, and its strongest frequency as about 442.5 Hz.
    #[test]
    fn a_sine_reads_its_tuning_in_cents() {
        let (cents, note, level, near, near_hertz) = (10.0, 440.0, 0.5, 0.2, 1.0);
        let played = note * OCTAVE.powf(cents / CENTS_AN_OCTAVE);
        let samples: Vec<f32> = (0..READ).map(|place| sine(played, level, place) as f32).collect();
        let spectrum = NoteSpectrum::new(&samples, RATE);
        let read = spectrum.cents_from(note).expect("a peak near the note");
        assert!((read - cents).abs() < near, "{read}");
        assert!((spectrum.strongest_hertz() - played).abs() < near_hertz);
    }

    /// A 2 kHz sine with a tone at 900 Hz 30 dB under it, where a fold would land, reads about -30 dB folded under
    /// it; the sine with a sub-oscillator an octave down reads nothing folded.
    #[test]
    fn energy_folded_under_a_note_is_read_and_a_sub_octave_is_not() {
        let (note, fold, level, quieter, near, clean) = (2000.0, 900.0, 0.5, -30.0, 1.0, -90.0);
        let fold_level = level * DECIBEL_BASE.powf(quieter / DECIBELS_A_DECADE);
        let with_fold: Vec<f32> = (0..READ)
            .map(|place| (sine(note, level, place) + sine(fold, fold_level, place)) as f32)
            .collect();
        let read = NoteSpectrum::new(&with_fold, RATE).folded_decibels(note).expect("a high note");
        assert!((read - quieter).abs() < near, "{read}");
        let with_sub: Vec<f32> = (0..READ)
            .map(|place| (sine(note, level, place) + sine(note / OCTAVE, level, place)) as f32)
            .collect();
        let read = NoteSpectrum::new(&with_sub, RATE).folded_decibels(note).expect("a high note");
        assert!(read < clean, "{read}");
    }
}
