// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What a linear filter does to a steady sine, as a complex gain at the sine's frequency: the two building blocks that
//! every filter's response is worked out from, a sample's delay and a trapezoidal integrator, and a response's level.

use std::f64::consts::{PI, TAU};

use rustfft::num_complex::Complex;

use crate::dsp::DECIBELS_A_DECADE;

/// A filter's gain at one frequency, its size the level and its angle the phase.
pub(crate) type Response = Complex<f64>;

/// The smallest gain whose level is worked out, so that silence has one.
const SMALLEST_GAIN: f64 = 1e-12;

/// A response that passes a sound as it is.
pub(crate) const UNCHANGED: Response = Complex::new(1.0, 0.0);

/// The response of a delay of one sample at a rate, z⁻¹.
pub(crate) fn sample_delay(hertz: f64, rate: f64) -> Response {
    Complex::from_polar(1.0, -TAU * hertz / rate)
}

/// One over the response of a trapezoidal integrator at a rate, j tan(π f / rate): what an analog filter's s becomes
/// once the integrators' gain, the tangent of the cutoff, is divided out of it.
pub(crate) fn integrator_inverse(hertz: f64, rate: f64) -> Response {
    Complex::new(0.0, (PI * hertz / rate).tan())
}

/// The response of a one-pole low-pass that goes a share of the way to its input each sample.
pub(crate) fn one_pole_low(share: f64, hertz: f64, rate: f64) -> Response {
    UNCHANGED * share / (UNCHANGED - sample_delay(hertz, rate) * (1.0 - share))
}

/// One trip round a loop: how much of the sound comes back, and how many samples it takes.
pub(crate) struct LoopTrip {
    pub(crate) response: Response,
    pub(crate) samples: f64,
}

/// How long a sound takes to fall 60 dB in loops whose sounds mix, at a rate, from a trip round each: each loop's loss
/// weighed by its length, as the time the sound spends in it.
pub(crate) fn fall_seconds(trips: impl IntoIterator<Item = LoopTrip>, rate: f64) -> f64 {
    let (mut decades, mut samples) = (0.0, 0.0);
    for trip in trips {
        decades += trip.response.norm().clamp(SMALLEST_GAIN, LARGEST_RETURN).log10();
        samples += trip.samples;
    }
    FALLEN_DECADES * samples / (rate * decades)
}

/// Sixty decibels down, in decades; and the most of a sound that a trip is taken to return, so that a fall ends.
const FALLEN_DECADES: f64 = -3.0;
const LARGEST_RETURN: f64 = 0.999_999;

/// A response's level in decibels.
pub(crate) fn decibels_of(response: Response) -> f64 {
    DECIBELS_A_DECADE * response.norm().max(SMALLEST_GAIN).log10()
}
