// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Drone's Dirt stage: the oscillators' mix driven through the curve its Dirt type chooses, each averaged over the
//! sample's span by its antiderivative (`../llamatron_designs/notes/synthesis/DRONE.md`, section 4).
// Antiderivative anti-aliasing after Parker, Zavalishin and Le Bivic (DAFx 2016); the curves and the implementation are
// our own.

use super::settings::DroneDirt;
use crate::dsp::saturation::{AntialiasedCurve, SaturationCurve, SmoothTanh};

/// Hard's cubic knee: 3/2 x - 1/2 x³ up to full scale at 1, flat past it, its antiderivative 3/4 x² - 1/8 x⁴ there and
/// |x| - 3/8 past it.
const KNEE_SLOPE: f64 = 1.5;
const KNEE_CUBE: f64 = 0.5;
const KNEE_AREA_SQUARE: f64 = 0.75;
const KNEE_AREA_FOURTH: f64 = 0.125;
const KNEE_AREA_AT_END: f64 = 0.375;
/// How much sooner Rasp's lower side bends than its upper, which sets where it flattens: at a third of full scale.
const RASP_LOWER_BEND: f64 = 3.0;

/// A transistor stage driven into saturation: straight through the middle, bending hard just before full scale.
fn hard_knee(x: f64) -> f64 {
    if x.abs() >= 1.0 {
        return x.signum();
    }
    KNEE_SLOPE * x - KNEE_CUBE * x * x * x
}

fn hard_knee_area(x: f64) -> f64 {
    if x.abs() >= 1.0 {
        return x.abs() - KNEE_AREA_AT_END;
    }
    let square = x * x;
    KNEE_AREA_SQUARE * square - KNEE_AREA_FOURTH * square * square
}

static HARD_KNEE: SaturationCurve =
    SaturationCurve { value: hard_knee, antiderivative: hard_knee_area };

/// A diode's lopsided bend: 1 - e^-x above zero, flattening at full scale, and (e^(a x) - 1) / a below, flattening at
/// a third of it, the two meeting at zero with one slope, so that a wave comes out lopsided, rich in even harmonics.
fn lopsided(x: f64) -> f64 {
    if x >= 0.0 {
        return -(-x).exp_m1();
    }
    (RASP_LOWER_BEND * x).exp_m1() / RASP_LOWER_BEND
}

fn lopsided_area(x: f64) -> f64 {
    if x >= 0.0 {
        return x + (-x).exp_m1();
    }
    let bend = RASP_LOWER_BEND;
    (bend * x).exp_m1() / (bend * bend) - x / bend
}

static LOPSIDED: SaturationCurve =
    SaturationCurve { value: lopsided, antiderivative: lopsided_area };

/// What one side's Dirt keeps from sample to sample: the tanh's averaging for Smooth, and every other curve's.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct DirtStage {
    smooth: SmoothTanh,
    curve: AntialiasedCurve,
}

impl DroneDirt {
    /// The curve at an input, unaveraged: where a bias leaves silence.
    pub(super) fn value(self, input: f64) -> f64 {
        match self {
            DroneDirt::Smooth => input.tanh(),
            DroneDirt::Hard => hard_knee(input),
            DroneDirt::Rasp => lopsided(input),
        }
    }
}

impl DirtStage {
    /// The curve of a Dirt type averaged from the last input to this one. Smooth keeps the tanh's own averaging, which
    /// reuses the last input's antiderivative.
    #[inline]
    pub(super) fn process(&mut self, dirt: DroneDirt, input: f64) -> f64 {
        match dirt {
            DroneDirt::Smooth => self.smooth.process(input),
            DroneDirt::Hard => self.curve.process(&HARD_KNEE, input),
            DroneDirt::Rasp => self.curve.process(&LOPSIDED, input),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Each curve's antiderivative is continuous at its joins and its difference over a short span is the curve's
    /// value there, so that the averaging reads the curve itself.
    #[test]
    fn each_dirt_curves_antiderivative_matches_its_curve() {
        let (span, close) = (1e-6, 1e-4);
        let inputs = [-3.0, -1.0, -0.4, 0.0, 0.3, 0.999, 1.0, 2.5];
        for curve in [&HARD_KNEE, &LOPSIDED] {
            for input in inputs {
                let slope = ((curve.antiderivative)(input + span)
                    - (curve.antiderivative)(input - span))
                    / (2.0 * span);
                let value = (curve.value)(input);
                assert!((slope - value).abs() < close, "{input}: {slope} against {value}");
            }
        }
    }
}
