// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Basic's oscillator: one plain wave, made every sample from its phase, its jumps smoothed by polyBLEPs.

use llamatron_names::spec;

use crate::dsp::{OCTAVE, SEMITONES_AN_OCTAVE};
use crate::parts::synth::oscillators::MOST_OSCILLATORS;
use crate::parts::synth::oscillators::{
    blep, frequency_of, list, number, word, Moves, OscillatorPart, OscillatorState, Partial, Value,
    Waveform, A_FREQUENCY, HIGHEST_PITCH, LOWEST_PITCH, MIDDLE_A, MOST_STEP, NARROWEST,
    PULSE_MIDDLE, WIDEST,
};
use crate::parts::Setting;
/// The cents of an octave; a Fine's tenths of a cent; and a Level's percent of full.
const CENTS_AN_OCTAVE: f64 = 1200.0;
const TENTHS_A_CENT: f64 = 10.0;
const PERCENT: f64 = 100.0;

/// Basic's oscillator from its spec: each oscillator its Wave, Detune, Fine and Level as the page writes them, one off
/// sounding nothing.
pub fn compiled(spec: &Value) -> OscillatorPart {
    let mut partials = Vec::new();
    // Each oscillator's settings fall back on their own defaults where it leaves them out.
    let default = |setting: &Setting| setting.default_read().unwrap_or(0.0);
    let unset_wave = super::WAVEFORM.default.text().unwrap_or(spec::OFF);
    for entry in list(spec, spec::OSCILLATORS).iter().take(super::PLAYED) {
        let Some(waveform) = Waveform::named(word(entry, spec::WAVEFORM, unset_wave)) else {
            continue;
        };
        let detune = number(entry, spec::DETUNE, default(&super::DETUNE));
        let fine = number(entry, spec::FINE, default(&super::FINE));
        let level = number(entry, spec::LEVEL, default(&super::LEVEL)) / PERCENT;
        partials.push(Partial {
            waveform,
            cents: detune + fine / TENTHS_A_CENT,
            level,
        });
    }
    OscillatorPart::Basic { partials }
}

pub(crate) fn basic_sample(
    partials: &[Partial],
    state: &mut OscillatorState,
    pitch: f64,
    moves: Moves,
    rate: f64,
) -> f64 {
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
        out += sample * (partial.level + moves.level).clamp(0.0, 1.0);
    }
    out
}
