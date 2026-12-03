// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The OTA filter: four transconductance stages in a loop, each charging its capacitor by the tanh of the difference
//! between its input and itself, so that a loud, fast edge is rounded and a loud, slow note passes clean. Drive pushes the sound through a curve ahead of
//! them, for the grit they do not give a low note. The stages are
//! integrated by the trapezoidal rule at four times the rate, eight when driven, and solved by Newton's method
//! (.claude/notes/synthesis/QUALITY_RESEARCH.md, 3.16).

use std::f64::consts::TAU;

use crate::dsp::cutoff::prewarped;
use crate::dsp::flushed;
use crate::dsp::four_stages::{fast_tanh, StageEquations, StageSpread, StageUnit, STAGES};
use crate::dsp::oversample::{StackedHalfbands, MOST_HALFBANDS};
use crate::dsp::saturation::DrivenInput;
use crate::parts::synth::filters::{DriveGain, Sample, Tuned};

/// Just under four, at which the loop would oscillate.
const MOST_FEEDBACK: f64 = 3.9;
/// A full-scale sample at Drive 0, and at full Drive, in units of a stage's knee.
const FULL_SCALE: f64 = 0.4;
const MOST_DRIVEN_LEVEL: f64 = 2.0;
/// How hard full Drive pushes the curve ahead of the stages.
const MOST_PUSH: f64 = 12.0;
const UNDRIVEN_HALFBANDS: usize = 2;
const CLOSE_ENOUGH: f64 = 1e-4;
const MOST_PASSES: usize = 5;
const COUPLING_HERTZ: f64 = 5.0;

pub static SPREAD: StageSpread = StageSpread {
    capacitors: 0.015,
    least_offset: 0.02,
    most_offset: 0.08,
};

/// An OTA's own settings, shared by every note.
#[derive(Clone, Copy, Debug)]
pub struct OtaSettings {
    pub unit: StageUnit,
    gain: DriveGain,
    push: f64,
    halfbands: usize,
}

impl OtaSettings {
    pub fn new(drive: f64) -> OtaSettings {
        OtaSettings {
            unit: StageUnit::seeded(0, &SPREAD),
            gain: DriveGain::new(drive, FULL_SCALE, MOST_DRIVEN_LEVEL),
            push: 1.0 + drive * MOST_PUSH,
            halfbands: if drive > 0.0 {
                MOST_HALFBANDS
            } else {
                UNDRIVEN_HALFBANDS
            },
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct OtaState {
    halfbands: StackedHalfbands,
    drive: DrivenInput,
    circuit: Circuit,
    coupled_in: f64,
    coupled_out: f64,
}

/// The stages' voltages and integrators, and the sample's coefficients.
#[derive(Clone, Copy, Debug, Default)]
struct Circuit {
    voltages: [f64; STAGES],
    earlier: [f64; STAGES],
    integrators: [f64; STAGES],
    gains: [f64; STAGES],
    feedback: f64,
}

impl OtaState {
    #[inline]
    pub fn process(&mut self, settings: &OtaSettings, tuned: Tuned, sample: Sample) -> f64 {
        let fast = sample.rate * (1usize << settings.halfbands) as f64;
        let warped = prewarped(tuned.held(sample.rate) / fast);
        for (gain, inverse) in self
            .circuit
            .gains
            .iter_mut()
            .zip(settings.unit.capacitor_inverses)
        {
            *gain = warped * inverse;
        }
        self.circuit.feedback = MOST_FEEDBACK * tuned.resonance;
        let OtaState {
            halfbands,
            drive,
            circuit,
            ..
        } = self;
        let out = halfbands.run(settings.halfbands, sample.input, &mut |input| {
            circuit.step(
                &settings.unit,
                drive.process(input, settings.push) * settings.gain.input,
            )
        });
        self.coupled(out, sample.rate) * settings.gain.output
    }

    /// The output through its coupling capacitor, which takes away any steady level.
    #[inline]
    fn coupled(&mut self, input: f64, rate: f64) -> f64 {
        let pole = 1.0 - TAU * COUPLING_HERTZ / rate;
        let out = input - self.coupled_in + pole * self.coupled_out;
        self.coupled_in = input;
        self.coupled_out = flushed(out);
        self.coupled_out
    }
}

impl Circuit {
    #[inline]
    fn step(&mut self, unit: &StageUnit, input: f64) -> f64 {
        // The first guess runs on in a straight line from the last two steps.
        let mut voltages: [f64; STAGES] =
            std::array::from_fn(|stage| 2.0 * self.voltages[stage] - self.earlier[stage]);
        for _ in 0..MOST_PASSES {
            let moves = self.equations(unit, input, &voltages).moves();
            let mut most: f64 = 0.0;
            for (voltage, by) in voltages.iter_mut().zip(moves) {
                *voltage += by;
                most = most.max(by.abs());
            }
            if most < CLOSE_ENOUGH {
                break;
            }
        }
        for (integrator, voltage) in self.integrators.iter_mut().zip(voltages) {
            *integrator = flushed(2.0 * voltage - *integrator);
        }
        self.earlier = self.voltages;
        self.voltages = voltages;
        voltages[STAGES - 1]
    }

    /// Each stage wants its integrator plus its gain times the tanh of its input less itself.
    #[inline]
    fn equations(&self, unit: &StageUnit, input: f64, voltages: &[f64; STAGES]) -> StageEquations {
        let mut wanted = [0.0; STAGES];
        let mut diagonal = [0.0; STAGES];
        let mut coupling = [0.0; STAGES];
        for stage in 0..STAGES {
            let before = match stage {
                0 => input - self.feedback * voltages[STAGES - 1],
                _ => voltages[stage - 1],
            };
            let curve = fast_tanh(before - voltages[stage] + unit.offsets[stage]);
            let gain = self.gains[stage];
            wanted[stage] =
                self.integrators[stage] + gain * (curve - unit.rests[stage]) - voltages[stage];
            coupling[stage] = gain * (1.0 - curve * curve);
            diagonal[stage] = 1.0 + coupling[stage];
        }
        StageEquations {
            from_last: coupling[0] * self.feedback,
            wanted,
            diagonal,
            coupling,
        }
    }
}
