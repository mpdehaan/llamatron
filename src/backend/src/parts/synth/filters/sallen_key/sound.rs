// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Sallen-Key filter, a resonant two-pole circuit of the early semi-modular monosynths: two one-pole sections and a
//! one-pole high-pass in the feedback loop, which give a two-pole slope whose resonance peaks hard, its loop saturating harder as the resonance nears the top, so that it growls rather than sings, stopping just
//! short of self-oscillation.
//!
//! The zero-delay-feedback model is read from sst-filters' K35Filter.h, by the Surge Synth Team, GPL-3.0-or-later,
//! itself adapted from Odin 2 by TheWaveWarden, GPL-3.0-or-later, after Will Pirkle's virtual-analog
//! design of the circuit. The implementation here is our own, the amplifier's limits solved inside the loop by Newton's
//! method at four times the rate.

use crate::dsp::cutoff::prewarped;
use crate::dsp::flushed;
use crate::dsp::four_stages::fast_tanh;
use crate::dsp::oversample::StackedHalfbands;
use crate::dsp::saturation::DrivenInput;
use crate::parts::synth::filters::{Sample, Tuned};

/// The loop gain at full resonance, as sst-filters has it: just short of two, where the loop would ring on by itself, so
/// that full resonance rings long after a note but never holds a tone with no input to stop it.
const MOST_LOOP_GAIN: f64 = 1.96;
/// How much harder the loop's saturation is pushed at full resonance than at none: the peak at the cutoff, tall near the
/// top, is squashed and grows the circuit's growl as the resonance rises, as the driven circuit screams near oscillation.
const EDGE_PUSH: f64 = 3.0;
/// The power the edge comes in by over the resonance, its cube.
const EDGE_CURVE: i32 = 3;
/// The least loop gain, so that the output, divided by it, stays finite.
const LEAST_LOOP_GAIN: f64 = 0.01;

/// The low-pass and high-pass forms of the circuit.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Form {
    #[default]
    Low,
    High,
}

/// How many halfbands the circuit runs behind.
const HALFBANDS: usize = 2;
const CLOSE_ENOUGH: f64 = 1e-6;
const MOST_PASSES: usize = 6;

/// The circuit's coefficients at one cutoff and resonance, its three one-pole sections' states, and its Drive.
#[derive(Clone, Copy, Debug, Default)]
pub struct SallenKeyState {
    halfbands: StackedHalfbands,
    circuit: Circuit,
    drive: DrivenInput,
}

#[derive(Clone, Copy, Debug, Default)]
struct Circuit {
    share: f64,
    low_beta: f64,
    high_beta: f64,
    loop_gain: f64,
    edge: f64,
    first: f64,
    feedback_high: f64,
    second: f64,
    /// The loop's saturated signal, from which the next step's is first guessed.
    solved: f64,
}

/// What a Sallen-Key is asked for: its form, and how hard Drive pushes the sound in, at least 1.
#[derive(Clone, Copy)]
pub struct SallenKeySettings {
    pub form: Form,
    pub push: f64,
}

/// One trapezoidal one-pole low-pass section: its output, its state carried for the next sample.
// After sst-filters' K35Filter.h doLpf (Surge Synth Team, GPL-3.0-or-later).
#[inline]
fn low_pass(share: f64, input: f64, state: &mut f64) -> f64 {
    let moved = (input - *state) * share;
    let out = moved + *state;
    *state = moved + out;
    out
}

/// The matching one-pole high-pass: what the low-pass leaves out.
#[inline]
fn high_pass(share: f64, input: f64, state: &mut f64) -> f64 {
    input - low_pass(share, input, state)
}

impl SallenKeyState {
    /// One sample through the circuit at a rate, pushed by Drive.
    #[inline]
    pub fn process(&mut self, settings: SallenKeySettings, tuned: Tuned, sample: Sample) -> f64 {
        let fast = sample.rate * (1usize << HALFBANDS) as f64;
        let held = tuned.held(sample.rate);
        self.circuit
            .prepare(settings.form, held / fast, tuned.resonance);
        let mut halfbands = self.halfbands;
        let out = halfbands.run(HALFBANDS, sample.input, &mut |input| {
            self.step(settings, input)
        });
        self.halfbands = halfbands;
        self.circuit.flush();
        out
    }

    #[inline]
    fn step(&mut self, settings: SallenKeySettings, input: f64) -> f64 {
        let driven = self.drive.process(input, settings.push);
        match settings.form {
            Form::Low => self.circuit.low(driven),
            Form::High => self.circuit.high(driven),
        }
    }
}

impl Circuit {
    /// Work out the coefficients for a cutoff's share of the rate and a resonance from 0 to 1.
    // After sst-filters' K35Filter.h makeCoefficients (Surge Synth Team, GPL-3.0-or-later), from Odin 2
    // (TheWaveWarden, GPL-3.0-or-later).
    #[inline]
    fn prepare(&mut self, form: Form, cutoff_share: f64, resonance: f64) {
        let g = prewarped(cutoff_share);
        let share = g / (1.0 + g);
        let loop_gain = (resonance * MOST_LOOP_GAIN).clamp(LEAST_LOOP_GAIN, MOST_LOOP_GAIN);
        self.share = share;
        self.loop_gain = loop_gain;
        // Cubed, so the edge stays out of the way through the middle of the range and comes in over its top third.
        self.edge = 1.0 + EDGE_PUSH * resonance.clamp(0.0, 1.0).powi(EDGE_CURVE);
        match form {
            Form::Low => {
                self.low_beta = (loop_gain - loop_gain * share) / (1.0 + g);
                self.high_beta = -1.0 / (1.0 + g);
            }
            Form::High => {
                self.low_beta = 1.0 / (1.0 + g);
                self.high_beta = -share / (1.0 + g);
            }
        }
    }

    /// The loop's signal after its amplifier, whose limits are inside the loop: what `fed + returned * curve(gain *
    /// signal)` settles at, the curve's slope at most one and `returned * gain` under a half, so that it has one answer.
    #[inline]
    fn settled(&mut self, fed: f64, gain: f64, returned: f64) -> f64 {
        let edge = self.edge;
        let mut signal = self.solved;
        for _ in 0..MOST_PASSES {
            let curve = fast_tanh(gain * signal * edge);
            let error = signal - returned * curve / edge - fed;
            let slope = 1.0 - returned * gain * (1.0 - curve * curve);
            let moved = error / slope;
            signal -= moved;
            if moved.abs() < CLOSE_ENOUGH {
                break;
            }
        }
        self.solved = flushed(signal);
        fast_tanh(gain * signal * edge) / edge
    }

    /// One step of the low-pass form, its amplifier saturating harder as the resonance nears the top.
    // After sst-filters' K35Filter.h process_lp (Surge Synth Team, GPL-3.0-or-later); the loop's solution is our own.
    #[inline]
    fn low(&mut self, input: f64) -> f64 {
        let share = self.share;
        let first = low_pass(share, input, &mut self.first);
        let fed = first + self.low_beta * self.second + self.high_beta * self.feedback_high;
        let returned = self.loop_gain * share * (1.0 - share);
        let saturated = self.settled(fed, 1.0, returned);
        let out = self.loop_gain * low_pass(share, saturated, &mut self.second);
        high_pass(share, out, &mut self.feedback_high);
        out / self.loop_gain
    }

    /// One step of the high-pass form.
    // After sst-filters' K35Filter.h process_hp (Surge Synth Team, GPL-3.0-or-later); the loop's solution is our own.
    #[inline]
    fn high(&mut self, input: f64) -> f64 {
        let share = self.share;
        let first = high_pass(share, input, &mut self.feedback_high);
        let fed = first + self.high_beta * self.second + self.low_beta * self.first;
        let out = self.settled(fed, self.loop_gain, share * (1.0 - share));
        let passed = high_pass(share, out, &mut self.second);
        low_pass(share, passed, &mut self.first);
        out / self.loop_gain
    }

    /// The sections' states flushed of values too small to matter, so that silence costs no denormal arithmetic.
    #[inline]
    fn flush(&mut self) {
        self.first = flushed(self.first);
        self.second = flushed(self.second);
        self.feedback_high = flushed(self.feedback_high);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dsp::testing::{sine, EIGHTH_SECOND, QUARTER_SECOND, RATE};

    /// A quiet sine, below where the loop's saturation bends it.
    const QUIET: f64 = 0.1;
    /// The cutoff the tests set, a sine well under it and one well over it, in hertz; and the level a passed sine keeps
    /// at least.
    const CUTOFF: f64 = 1_000.0;
    const LOW_HERTZ: f64 = 100.0;
    const HIGH_HERTZ: f64 = 8_000.0;
    const PASSED: f64 = 0.8;

    /// One sample through a form of the filter at a resonance.
    fn played(state: &mut SallenKeyState, form: Form, resonance: f64, input: f64) -> f64 {
        let settings = SallenKeySettings { form, push: 1.0 };
        let tuned = Tuned {
            cutoff: CUTOFF,
            resonance,
        };
        let sample = Sample { input, rate: RATE };
        state.process(settings, tuned, sample)
    }

    /// The loudest a quiet sine comes out of a form of the filter at a resonance, against its own level, over the second
    /// half of a quarter second, once the filter has settled.
    fn steady_state_level(form: Form, frequency: f64, resonance: f64) -> f64 {
        let mut state = SallenKeyState::default();
        let mut most: f64 = 0.0;
        for place in 0..QUARTER_SECOND {
            let input = sine(frequency, QUIET, place);
            let out = played(&mut state, form, resonance, input) / QUIET;
            if place > EIGHTH_SECOND {
                most = most.max(out.abs());
            }
        }
        most
    }

    /// The low-pass passes a low sine and cuts a high one, and at full resonance a click rings long but dies away.
    #[test]
    fn the_low_pass_cuts_above_its_cutoff_and_rings_without_oscillating() {
        let (no_resonance, cut) = (0.0, 0.05);
        assert!(
            steady_state_level(Form::Low, LOW_HERTZ, no_resonance) > PASSED,
            "a low sine passes"
        );
        assert!(
            steady_state_level(Form::Low, HIGH_HERTZ, no_resonance) < cut,
            "a high sine is cut"
        );
        let ringing = |from: f64, to: f64| {
            let mut state = SallenKeyState::default();
            let mut most: f64 = 0.0;
            for place in 0..(RATE * to) as usize {
                let click = if place == 0 { 1.0 } else { 0.0 };
                let out = played(&mut state, Form::Low, 1.0, click);
                if place as f64 > RATE * from {
                    most = most.max(out.abs());
                }
            }
            most
        };
        let (soon, later, long_after, last_tenth) = (0.01, 0.02, 1.0, 0.9);
        let (still_ringing, silent) = (0.001, 1e-6);
        assert!(
            ringing(soon, later) > still_ringing,
            "full resonance still rings 10 ms after a click"
        );
        assert!(
            ringing(last_tenth, long_after) < silent,
            "and is silent a second later"
        );
    }

    /// The high-pass cuts a low sine and passes a high one.
    #[test]
    fn the_high_pass_cuts_below_its_cutoff() {
        let (lowest_hertz, no_resonance, cut) = (50.0, 0.0, 0.1);
        assert!(
            steady_state_level(Form::High, lowest_hertz, no_resonance) < cut,
            "a low sine is cut"
        );
        assert!(
            steady_state_level(Form::High, HIGH_HERTZ, no_resonance) > PASSED,
            "a high sine passes"
        );
    }
}
