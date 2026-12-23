// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Filters made of trapezoidal integrators, which stay smooth when their frequency moves every sample: a one-pole
//! giving its low and high outputs, and a two-pole state-variable filter giving its low, band and high outputs, from
//! which the equalizers mix their cuts and shelves.
// After Andrew Simper, "Linear Trap Integrated SVF" (Cytomic technical paper, 2013), and Vadim Zavalishin, "The Art of
// VA Filter Design" (2018); our own implementation.

use std::f64::consts::PI;

use super::response::{integrator_inverse, Response, UNCHANGED};
use super::{flushed, HIGHEST_SHARE};

/// The integrators' gain at a frequency, the tangent of its share of the rate, held under the top of the band, so that
/// the filter's corner lands exactly on it.
pub(crate) fn integrator_gain(hertz: f64, rate: f64) -> f64 {
    let held = hertz.clamp(0.0, HIGHEST_SHARE * rate);
    (PI * held / rate).tan()
}

/// A one-pole of one trapezoidal integrator.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct OnePoleSplit {
    state: f64,
}

/// What a one-pole gives: what lies under its corner and what lies over it, which add up to its input.
#[derive(Clone, Copy, Debug)]
pub(crate) struct OnePoleOutputs {
    pub(crate) low: f64,
    pub(crate) high: f64,
}

/// What a one-pole's two outputs do to a steady sine.
pub(crate) struct OnePoleResponse {
    pub(crate) low: Response,
    pub(crate) high: Response,
}

impl OnePoleResponse {
    /// A one-pole's at a frequency, its corner's integrator gain as `OnePoleSplit::process` takes it.
    pub(crate) fn new(gain: f64, hertz: f64, rate: f64) -> OnePoleResponse {
        let s = integrator_inverse(hertz, rate) / gain;
        let low = UNCHANGED / (UNCHANGED + s);
        OnePoleResponse { low, high: low * s }
    }
}

impl OnePoleSplit {
    /// One sample split at the corner whose integrator gain is given.
    #[inline]
    pub(crate) fn process(&mut self, input: f64, gain: f64) -> OnePoleOutputs {
        let share = gain / (1.0 + gain);
        let step = (input - self.state) * share;
        let low = step + self.state;
        self.state = flushed(low + step);
        OnePoleOutputs { low, high: input - low }
    }

    pub(crate) fn reset(&mut self) {
        self.state = 0.0;
    }
}

/// A two-pole state-variable filter's coefficients, for its integrators' gain and its damping, two over its Q.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct SvfCoefficients {
    first: f64,
    second: f64,
    third: f64,
    pub(crate) damping: f64,
}

impl SvfCoefficients {
    pub(crate) fn new(gain: f64, damping: f64) -> SvfCoefficients {
        let first = 1.0 / (1.0 + gain * (gain + damping));
        let second = gain * first;
        SvfCoefficients { first, second, third: gain * second, damping }
    }

    /// What the filter's outputs do to a steady sine of a frequency at a rate: the integrators' gain, which the
    /// coefficients were worked out from, is the second's ratio to the first.
    pub(crate) fn response(&self, hertz: f64, rate: f64) -> SvfResponse {
        SvfResponse::new(integrator_inverse(hertz, rate) * (self.first / self.second), self.damping)
    }
}

/// What a state-variable filter's outputs do to a steady sine.
#[derive(Clone, Copy)]
pub(crate) struct SvfResponse {
    pub(crate) low: Response,
    pub(crate) band: Response,
    pub(crate) high: Response,
}

impl SvfResponse {
    /// The outputs' at a value of the analog filter's s, 1 in size at its corner, and a damping.
    pub(crate) fn new(s: Response, damping: f64) -> SvfResponse {
        let low = UNCHANGED / (s * s + s * damping + UNCHANGED);
        let band = low * s;
        SvfResponse { low, band, high: band * s }
    }
}

/// What a state-variable filter gives: its low, band and high outputs.
#[derive(Clone, Copy, Debug)]
pub(crate) struct SvfOutputs {
    pub(crate) low: f64,
    pub(crate) band: f64,
    pub(crate) high: f64,
}

/// A two-pole state-variable filter of two trapezoidal integrators.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Svf {
    first_state: f64,
    second_state: f64,
}

impl Svf {
    #[inline]
    pub(crate) fn process(&mut self, input: f64, coefficients: &SvfCoefficients) -> SvfOutputs {
        let from_second = input - self.second_state;
        let band = coefficients.first * self.first_state + coefficients.second * from_second;
        let low = self.second_state
            + coefficients.second * self.first_state
            + coefficients.third * from_second;
        self.first_state = flushed(2.0 * band - self.first_state);
        self.second_state = flushed(2.0 * low - self.second_state);
        SvfOutputs { low, band, high: input - coefficients.damping * band - low }
    }

    pub(crate) fn reset(&mut self) {
        self.first_state = 0.0;
        self.second_state = 0.0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dsp::testing::{level_change, RATE};
    use crate::dsp::BUTTERWORTH_Q;

    /// Which of the filter's outputs a test hears.
    #[derive(Clone, Copy, PartialEq, Eq)]
    enum SvfOutput {
        Low,
        High,
    }

    /// The level in decibels of a steady sine through a low or high output, once settled.
    fn level(hertz: f64, corner: f64, heard: SvfOutput) -> f64 {
        let coefficients = SvfCoefficients::new(integrator_gain(corner, RATE), 1.0 / BUTTERWORTH_Q);
        let mut filter = Svf::default();
        level_change(hertz, 1.0, |input| {
            let outputs = filter.process(input, &coefficients);
            match heard {
                SvfOutput::Low => outputs.low,
                SvfOutput::High => outputs.high,
            }
        })
    }

    /// At a Q of a Butterworth's, the low and the high outputs are 3 dB down at the corner and pass the band away from
    /// it, the low output under it and the high over it.
    #[test]
    fn the_state_variable_filter_is_a_butterworth_at_its_corner() {
        let corner = 1_000.0;
        let (under, over) = (100.0, 10_000.0);
        let (half_power, near) = (-3.01, 0.05);
        assert!((level(corner, corner, SvfOutput::Low) - half_power).abs() < near);
        assert!((level(corner, corner, SvfOutput::High) - half_power).abs() < near);
        assert!(level(under, corner, SvfOutput::Low).abs() < near);
        assert!(level(over, corner, SvfOutput::High).abs() < near);
    }
}
