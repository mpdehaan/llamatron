// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The curves several parts saturate through, and their anti-aliased forms: the log of the hyperbolic cosine, the
//! antiderivative of tanh, a tanh averaged over each sample's span by it, and a cheap soft limit close to tanh.

/// Two inputs closer than this are one: the antiderivative's difference over them would lose its precision, so the
/// curve is read at their middle instead.
pub const CLOSEST_INPUTS: f64 = 1e-6;

/// The log of the hyperbolic cosine, the antiderivative of tanh, written so that it never overflows.
#[inline]
pub fn log_cosh(x: f64) -> f64 {
    let size = x.abs();
    size + (-TWICE * size).exp().ln_1p() - std::f64::consts::LN_2
}

/// Twice, by which log cosh's exponent and a span's midpoint are reckoned.
const TWICE: f64 = 2.0;
/// The soft limit's ends, where it reaches one, and its Padé coefficients: x(27 + x²)/(27 + 9x²).
pub const SOFT_LIMIT_END: f64 = 3.0;
const PADE_CONSTANT: f64 = 27.0;
const PADE_SQUARE: f64 = 9.0;

/// A soft limit close to tanh and far cheaper, x(27 + x²)/(27 + 9x²), held at its ends past three, where it reaches one.
// After stmlib's SoftLimit (stmlib/dsp/dsp.h, Emilie Gillet, MIT); the implementation here is our own.
#[inline]
pub fn soft_limit(x: f64) -> f64 {
    let held = x.clamp(-SOFT_LIMIT_END, SOFT_LIMIT_END);
    let square = held * held;
    held * (PADE_CONSTANT + square) / (PADE_CONSTANT + PADE_SQUARE * square)
}

/// What the soft limit scales a value by, soft_limit(y)/y, worked out without the division, inside its ends.
#[inline]
pub fn soft_limit_share(y: f64) -> f64 {
    let square = y * y;
    (PADE_CONSTANT + square) / (PADE_CONSTANT + PADE_SQUARE * square)
}

/// A tanh whose output is its average over the span from the last input to this one, by its antiderivative, so that a
/// curve pushed hard folds far less back down; what a filter's Drive runs on.
// Antiderivative anti-aliasing after Parker, Zavalishin and Le Bivic (DAFx 2016); our own implementation.
#[derive(Clone, Copy, Debug, Default)]
pub struct SmoothTanh {
    previous: f64,
    /// The last input's log cosh, kept so that a sample works out one antiderivative rather than two; read only while
    /// `curve_known` holds, since a span too short for the antiderivative leaves it unworked.
    previous_curve: f64,
    curve_known: bool,
}

impl SmoothTanh {
    /// The tanh's average from the last input to this one.
    #[inline]
    pub fn process(&mut self, input: f64) -> f64 {
        let span = input - self.previous;
        if span.abs() < CLOSEST_INPUTS {
            let out = ((input + self.previous) / TWICE).tanh();
            self.previous = input;
            self.curve_known = false;
            return out;
        }
        let curve = log_cosh(input);
        let previous_curve = if self.curve_known {
            self.previous_curve
        } else {
            log_cosh(self.previous)
        };
        self.previous = input;
        self.previous_curve = curve;
        self.curve_known = true;
        (curve - previous_curve) / span
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The smoothed tanh is the average of tanh over each span, whichever way it got there: through a run of moving
    /// inputs, where each sample reuses the last input's antiderivative, through a held input, where the span is too
    /// short and the curve is read at the middle, and through a moving input again after a held one.
    #[test]
    fn the_smoothed_tanh_averages_over_every_span() {
        let (low, high, held) = (-2.5, 3.0, 0.7);
        let inputs = [low, high, low, held, held, held, high, low, held, high];
        let mut curve = SmoothTanh::default();
        let mut previous = 0.0;
        for input in inputs {
            let span: f64 = input - previous;
            let average = if span.abs() < CLOSEST_INPUTS {
                ((input + previous) / TWICE).tanh()
            } else {
                (log_cosh(input) - log_cosh(previous)) / span
            };
            assert_eq!(curve.process(input), average, "from {previous} to {input}");
            previous = input;
        }
    }
}
