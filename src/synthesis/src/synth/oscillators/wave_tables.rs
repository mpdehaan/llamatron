// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! One waveform's band-limited tables at one gain, two to an octave, built once for each cycle and sample rate.
//!
//! Every band is scaled by the largest peak any of them has, so that a harmonic plays as loud on every note that holds
//! it (../llamatron_designs/notes/synthesis/WAVETABLES.md, 2). Built when an instrument is compiled, never while playing.

use std::sync::{Arc, Mutex, PoisonError};

use super::tables::{CycleSpectrum, LOWEST_FREQUENCY, SMALLEST_PEAK, TABLE_SIZE};
use crate::dsp::{cubic, OCTAVE};

const BANDS_AN_OCTAVE: f64 = 2.0;
/// The bands from the lowest frequency an oscillator plays to the highest, 8 Hz to 20 kHz.
const BANDS: usize = 23;
/// The samples copied past a table's end, beside the one before its start, so that a read at any position, the table's
/// very end included, finds its points in a row.
const POINTS_AFTER: usize = 3;

/// Every waveform's tables built so far. The waveforms are a fixed few, so the list stops growing.
static BUILT: Mutex<Vec<Arc<WaveTables>>> = Mutex::new(Vec::new());

/// One waveform's tables, a band each, lowest first.
pub struct WaveTables {
    cycle: Vec<f64>,
    rate: f64,
    bands: Vec<Vec<f32>>,
}

impl WaveTables {
    /// The tables of a cycle at a sample rate, built the first time and shared from then on.
    pub(crate) fn shared(cycle: Vec<f64>, rate: f64) -> Arc<WaveTables> {
        let mut built = BUILT.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(tables) = built.iter().find(|one| one.rate == rate && one.cycle == cycle) {
            return Arc::clone(tables);
        }
        let tables = Arc::new(WaveTables::new(cycle, rate));
        built.push(Arc::clone(&tables));
        tables
    }

    fn new(cycle: Vec<f64>, rate: f64) -> WaveTables {
        let mut spectrum = CycleSpectrum::new(&cycle);
        let tables: Vec<Vec<f64>> =
            (0..BANDS).map(|band| spectrum.table_below(rate / 2.0, band_top(band))).collect();
        let peak = tables.iter().flatten().fold(SMALLEST_PEAK, |most, value| most.max(value.abs()));
        let bands = tables
            .iter()
            .map(|table| {
                (0..1 + TABLE_SIZE + POINTS_AFTER)
                    .map(|place| (table[(place + TABLE_SIZE - 1) % TABLE_SIZE] / peak) as f32)
                    .collect()
            })
            .collect();
        WaveTables { cycle, rate, bands }
    }

    /// The band a frequency reads.
    pub(crate) fn band_of(frequency: f64) -> usize {
        let octaves = (frequency / LOWEST_FREQUENCY).log2().max(0.0);
        ((octaves * BANDS_AN_OCTAVE) as usize).min(BANDS - 1)
    }

    /// A band's value at a position in its cycle, from 0 to `TABLE_SIZE`.
    #[inline]
    pub(crate) fn read(&self, band: usize, position: f64) -> f64 {
        let index = position as usize;
        let around = &self.bands[band][index..index + cubic::POINTS];
        let points = std::array::from_fn(|place| f64::from(around[place]));
        cubic::between(points, position - index as f64)
    }
}

/// The highest frequency that reads a band.
fn band_top(band: usize) -> f64 {
    LOWEST_FREQUENCY * OCTAVE.powf((band + 1) as f64 / BANDS_AN_OCTAVE)
}

#[cfg(test)]
mod tests {
    use rustfft::num_complex::Complex;

    use super::*;
    use crate::dsp::testing::RATE;

    const NEAR: f64 = 1e-4;

    fn narrow_pulse() -> Vec<f64> {
        vec![1.0, -1.0, -1.0, -1.0, -1.0, -1.0, -1.0, -1.0]
    }

    /// The size of a band's fundamental, on a scale of its own.
    fn fundamental(band: &[f32]) -> f64 {
        let mut sums = Complex::new(0.0, 0.0);
        for (place, value) in band[1..=TABLE_SIZE].iter().enumerate() {
            let turn = std::f64::consts::TAU * place as f64 / TABLE_SIZE as f64;
            sums += Complex::from_polar(f64::from(*value), turn);
        }
        sums.norm()
    }

    #[test]
    fn the_fundamental_is_as_loud_in_every_band_and_no_band_passes_one() {
        let tables = WaveTables::shared(narrow_pulse(), RATE);
        let lowest = fundamental(&tables.bands[0]);
        for (place, band) in tables.bands.iter().enumerate() {
            assert!((fundamental(band) / lowest - 1.0).abs() < NEAR, "band {place}");
            assert!(band.iter().all(|value| f64::from(value.abs()) < 1.0 + NEAR), "band {place}");
        }
    }

    #[test]
    fn a_waveforms_tables_are_built_once_for_a_rate() {
        let (first, again) =
            (WaveTables::shared(narrow_pulse(), RATE), WaveTables::shared(narrow_pulse(), RATE));
        assert!(Arc::ptr_eq(&first, &again));
        let other_rate = 2.0 * RATE;
        assert!(!Arc::ptr_eq(&first, &WaveTables::shared(narrow_pulse(), other_rate)));
    }
}
