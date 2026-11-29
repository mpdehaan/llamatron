// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Basic's oscillator: one plain wave, made every sample from its phase, its jumps smoothed by polyBLEPs.

use llamatron_names::spec;

use crate::dsp::{OCTAVE, SEMITONES_AN_OCTAVE};
use crate::parts::synth::oscillators::MOST_OSCILLATORS;
use crate::parts::synth::oscillators::*;
/// The cents of an octave; a Fine's tenths of a cent; a Level's percent of full; and how many of its oscillators Basic
/// plays, its first alone, a set from before it had one keeping only that.
const CENTS_AN_OCTAVE: f64 = 1200.0;
const TENTHS_A_CENT: f64 = 10.0;
const PERCENT: f64 = 100.0;
const BASIC_OSCILLATORS: usize = 1;

/// Basic's oscillator from its spec: each oscillator its Wave, Detune, Fine and Level as the page writes them, one off
/// sounding nothing.
pub fn compiled(spec: &Value) -> OscillatorPart {
    let mut partials = Vec::new();
    for entry in list(spec, spec::OSCILLATORS).iter().take(BASIC_OSCILLATORS) {
        let setting = |name: &str| super::OSCILLATOR_DEFAULTS.get(name);
        let unset_wave = setting(spec::WAVEFORM)
            .and_then(|wave| wave.text())
            .unwrap_or(spec::OFF);
        let Some(waveform) = Waveform::named(word(entry, spec::WAVEFORM, unset_wave)) else {
            continue;
        };
        let detune = number(entry, spec::DETUNE, 0.0);
        let fine = number(entry, spec::FINE, 0.0);
        let level = number(entry, spec::LEVEL, PERCENT) / PERCENT;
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
        out += sample * partial.level;
    }
    out
}
