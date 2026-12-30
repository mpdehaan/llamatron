// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Oh3's oscillator, the acid bass's: its saw as Open303 draws it, its square shaped from the saw, and the high-pass that
//! couples it into the Diode filter, after Open303 by Robin Schmidt (Copyright (c) 2009, www.rs-met.com), MIT license,
//! whose constants were measured from the circuit.

use llamatron_core::editing::described::HasSettings;

use super::settings::{AcidWave, Oh3Oscillators};
use super::ACID_WAVE;
use crate::dsp::CENTS_A_SEMITONE;
use crate::synth::oscillators::tuning::TUNE;
use crate::synth::oscillators::wave_tables::WaveTables;
use crate::synth::oscillators::{
    frequency_of, wrapped, CompiledOscillators, OnePoleHighpass, OscillatorState, TABLE_SIZE,
};

/// The square: the saw through a tanh this steep, offset so that it switches a little off the middle, shifted half a
/// cycle, and played at half the saw's level.
const SQUARE_SHAPER_GAIN: f64 = 69.8232412342666;
const SQUARE_SHAPER_OFFSET: f64 = 4.37;
const SQUARE_LEVEL: f64 = 0.5;
/// The high-pass coupling the oscillator into the filter.
pub(crate) const COUPLING_HIGHPASS_HZ: f64 = 44.486;

/// After Open303 by Robin Schmidt (Copyright (c) 2009, www.rs-met.com), MIT license: its `fillWithSquare303`, the square
/// table.
/// After Open303 by Robin Schmidt (Copyright (c) 2009, www.rs-met.com), MIT license: its `fillWithSaw303`, the saw
/// table.
/// One cycle of the saw as Open303 draws it: rising from 0 to 1 over the first half, then from -1 to 0.
pub(crate) fn saw_cycle(length: usize) -> Vec<f64> {
    let half = length / 2;
    (0..length)
        .map(|place| {
            if place < half {
                place as f64 / (half as f64 - 1.0)
            } else {
                -1.0 + (place - half) as f64 / (length - half) as f64
            }
        })
        .collect()
}

/// One cycle of the square, from one cycle of a rising saw of a length.
pub(crate) fn square_cycle(length: usize) -> Vec<f64> {
    let half = length / 2;
    (0..length)
        .map(|place| {
            // The saw as Open303 draws it, rising from 0 to 1 over the first half, then from -1 to 0, read half a cycle on.
            let shifted = (place + half) % length;
            let saw = if shifted < half {
                shifted as f64 / (half as f64 - 1.0)
            } else {
                -1.0 + (shifted - half) as f64 / (length - half) as f64
            };
            -(SQUARE_SHAPER_GAIN * saw + SQUARE_SHAPER_OFFSET).tanh() * SQUARE_LEVEL
        })
        .collect()
}

/// Oh3's oscillator from its settings: Open303's saw or its shaped square, as band-limited tables, and its Tune in
/// semitones.
pub(crate) fn compiled(settings: &Oh3Oscillators, rate: f64) -> CompiledOscillators {
    let cycle = match settings.get(&ACID_WAVE) {
        AcidWave::Saw => saw_cycle(TABLE_SIZE),
        AcidWave::Square => square_cycle(TABLE_SIZE),
    };
    CompiledOscillators::Acid {
        tables: WaveTables::shared(cycle, rate),
        tuning: settings.get(&TUNE) as f64 / CENTS_A_SEMITONE,
        rate,
    }
}

/// One sample of Oh3: its table read at the note's pitch, inverted and coupled through the high-pass, as Open303's
/// oscillator feeds its filter.
pub(crate) fn acid_sample(
    tables: &WaveTables,
    state: &mut OscillatorState,
    pitch: f64,
    rate: f64,
) -> f64 {
    if state.speeds_for != pitch || state.speeds[0] == 0.0 {
        state.speeds[0] = frequency_of(pitch) * TABLE_SIZE as f64 / rate;
        state.speeds_for = pitch;
    }
    let speed = state.speeds[0];
    let position = state.phases[0];
    state.phases[0] = wrapped(position + speed);
    let out = -tables.read(state.band, position);
    state
        .coupling
        .get_or_insert_with(|| OnePoleHighpass::new(COUPLING_HIGHPASS_HZ, rate))
        .process(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The square is shaped from the saw: it sits near its two levels most of the cycle, and is not centered on nothing.
    #[test]
    fn the_square_is_shaped_from_the_saw() {
        let (length, near_a_level, most_of_it) = (2048, 0.45, 1900);
        let cycle = square_cycle(length);
        let near_levels = cycle.iter().filter(|value| value.abs() > near_a_level).count();
        assert!(near_levels > most_of_it, "{near_levels}");
    }
}
