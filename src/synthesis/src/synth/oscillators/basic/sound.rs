// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Basic's oscillator: one plain wave, made every sample from its phase, its jumps smoothed by polyBLEPs.

use llamatron_core::editing::described::HasSettings;

use super::settings::BasicOscillators;
use super::{DETUNE, FINE, LEVEL, WAVEFORM};
use crate::dsp::smoother::GlidingValue;
use crate::dsp::{CENTS_AN_OCTAVE, OCTAVE, PERCENT, SEMITONES_AN_OCTAVE};
use crate::synth::oscillators::{
    blep, detuning, frequency_of, CompiledOscillators, DetunedWave, OscillatorState, SampledNote,
    Waveform, A_FREQUENCY, HIGHEST_PITCH, LOWEST_PITCH, MIDDLE_A, MOST_OSCILLATORS, MOST_STEP,
    NARROWEST, PULSE_MIDDLE, WIDEST,
};

/// Basic's oscillator from its settings: each oscillator it plays its Wave, Detune, Fine and Level, one off sounding
/// nothing.
pub(crate) fn compiled(settings: &BasicOscillators) -> CompiledOscillators {
    let mut partials = Vec::new();
    for oscillator in settings.played() {
        let Some(waveform) = oscillator.get(&WAVEFORM).waveform() else {
            continue;
        };
        let cents = detuning::cents_of(oscillator.get(&DETUNE), oscillator.get(&FINE));
        let level = oscillator.get(&LEVEL) as f64 / PERCENT;
        partials.push(DetunedWave { waveform, cents, level: GlidingValue::new(level) });
    }
    CompiledOscillators::Basic { partials }
}

pub(crate) fn basic_sample(
    partials: &[DetunedWave],
    state: &mut OscillatorState,
    note: SampledNote,
) -> f64 {
    let SampledNote { pitch, moves, rate, edit_left, .. } = note;
    let mut out = 0.0;
    let wanted = pitch + moves.pitch;
    if state.speeds_for != wanted || state.speeds[0] == 0.0 {
        for (place, partial) in partials.iter().enumerate().take(MOST_OSCILLATORS) {
            let octaves =
                (wanted - MIDDLE_A) / SEMITONES_AN_OCTAVE + partial.cents / CENTS_AN_OCTAVE;
            // In cycles a sample, held under half the rate and within hearing (frequency_of's bounds).
            let lowest = frequency_of(LOWEST_PITCH);
            let frequency =
                (A_FREQUENCY * OCTAVE.powf(octaves)).clamp(lowest, frequency_of(HIGHEST_PITCH));
            state.speeds[place] = (frequency / rate).min(MOST_STEP);
        }
        state.speeds_for = wanted;
    }
    // A pulse's width is moved by the Mod Matrix's Pulse width.
    let width = (PULSE_MIDDLE + moves.width).clamp(NARROWEST, WIDEST);
    for (place, partial) in partials.iter().enumerate().take(MOST_OSCILLATORS) {
        let step = state.speeds[place];
        let at = state.phases[place];
        state.phases[place] = (at + step).fract();
        let sample = match partial.waveform {
            Waveform::Sine => blep::sine(at),
            Waveform::Saw => blep::saw(at, step),
            Waveform::Square => blep::pulse(at, step, PULSE_MIDDLE),
            Waveform::Pulse => blep::pulse(at, step, width),
            Waveform::Triangle => blep::triangle(at, step),
        };
        // The Mod Matrix moves the oscillator's Level, from none to full.
        out += sample * (partial.level.value(edit_left) + moves.level).clamp(0.0, 1.0);
    }
    out
}
