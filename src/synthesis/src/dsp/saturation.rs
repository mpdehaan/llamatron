// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The curves several parts saturate through, and their anti-aliased forms: the log of the hyperbolic cosine, the
//! antiderivative of tanh, a tanh averaged over each sample's span by it, and a cheap soft limit close to tanh.

use crate::dsp::smoother::GlidingValue;

/// Two inputs closer than this are one: the antiderivative's difference over them would lose its precision, so the
/// curve is read at their middle instead.
pub(crate) const CLOSEST_INPUTS: f64 = 1e-6;
const CLOSEST_SPAN: f64 = 1e-5;

/// The log of the hyperbolic cosine, the antiderivative of tanh, written so that it never overflows.
#[inline]
pub(crate) fn log_cosh(x: f64) -> f64 {
    let size = x.abs();
    size + (-2.0 * size).exp().ln_1p() - std::f64::consts::LN_2
}

/// The soft limit's ends, where it reaches one, and its Padé coefficients: x(27 + x²)/(27 + 9x²).
pub(crate) const SOFT_LIMIT_END: f64 = 3.0;
const PADE_CONSTANT: f64 = 27.0;
const PADE_SQUARE: f64 = 9.0;

/// A soft limit close to tanh and far cheaper, x(27 + x²)/(27 + 9x²), held at its ends past three, where it reaches one.
// After stmlib's SoftLimit (stmlib/dsp/dsp.h, Emilie Gillet, MIT); the implementation here is our own.
#[inline]
pub(crate) fn soft_limit(x: f64) -> f64 {
    let held = x.clamp(-SOFT_LIMIT_END, SOFT_LIMIT_END);
    let square = held * held;
    held * (PADE_CONSTANT + square) / (PADE_CONSTANT + PADE_SQUARE * square)
}

/// A curve that a sound is shaped through, and its antiderivative.
#[derive(Clone, Copy)]
pub(crate) struct SaturationCurve {
    pub(crate) value: fn(f64) -> f64,
    pub(crate) antiderivative: fn(f64) -> f64,
}

/// The soft limit's antiderivative at its end, past which it is a straight line.
const SOFT_LIMIT_AREA_AT_END: f64 = 3.813_208_866;
const SOFT_LIMIT_SQUARE_DIVISOR: f64 = 18.0;
const SOFT_LIMIT_LOG_SHARE: f64 = 4.0 / 3.0;

fn soft_limit_area(x: f64) -> f64 {
    let size = x.abs();
    if size > SOFT_LIMIT_END {
        return SOFT_LIMIT_AREA_AT_END + size - SOFT_LIMIT_END;
    }
    let square = x * x;
    square / SOFT_LIMIT_SQUARE_DIVISOR + SOFT_LIMIT_LOG_SHARE * (square + SOFT_LIMIT_END).ln()
}

pub(crate) static SOFT_LIMIT: SaturationCurve =
    SaturationCurve { value: soft_limit, antiderivative: soft_limit_area };

/// A curve's output as its average over the span from the last input to this one, so that it folds less back down.
// Antiderivative anti-aliasing after Parker, Zavalishin and Le Bivic (DAFx 2016); our own implementation.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct AntialiasedCurve {
    previous: f64,
}

impl AntialiasedCurve {
    #[inline]
    pub(crate) fn process(&mut self, curve: &SaturationCurve, input: f64) -> f64 {
        let previous = std::mem::replace(&mut self.previous, input);
        let span = input - previous;
        if span.abs() < CLOSEST_SPAN {
            return (curve.value)((input + previous) / 2.0);
        }
        ((curve.antiderivative)(input) - (curve.antiderivative)(previous)) / span
    }
}

/// A tanh whose output is its average over the span from the last input to this one, by its antiderivative, so that a
/// curve pushed hard folds far less back down; what a filter's Drive runs on.
// Antiderivative anti-aliasing after Parker, Zavalishin and Le Bivic (DAFx 2016); our own implementation.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct SmoothTanh {
    previous: f64,
    /// The last input's log cosh, kept so that a sample works out one antiderivative rather than two; read only while
    /// `curve_known` holds, since a span too short for the antiderivative leaves it unworked.
    previous_curve: f64,
    curve_known: bool,
}

impl SmoothTanh {
    /// The tanh's average from the last input to this one.
    #[inline]
    pub(crate) fn process(&mut self, input: f64) -> f64 {
        let span = input - self.previous;
        if span.abs() < CLOSEST_INPUTS {
            let out = ((input + self.previous) / 2.0).tanh();
            self.previous = input;
            self.curve_known = false;
            return out;
        }
        let curve = log_cosh(input);
        let previous_curve =
            if self.curve_known { self.previous_curve } else { log_cosh(self.previous) };
        self.previous = input;
        self.previous_curve = curve;
        self.curve_known = true;
        (curve - previous_curve) / span
    }
}

/// How hard a sound is pushed into a curve, and how much of the curve is heard in place of the sound as it comes: none
/// at a push of 1, all of it at any other, each gliding where an edit moves it, so that the curve comes in and goes out
/// with no step.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Push {
    gain: GlidingValue,
    share: GlidingValue,
}

/// A push at one sample.
#[derive(Clone, Copy)]
pub(crate) struct PushNow {
    pub(crate) gain: f64,
    pub(crate) share: f64,
}

impl Push {
    /// A push by a gain, 1 for a sound untouched.
    pub(crate) fn new(gain: f64) -> Push {
        let share = if gain == 1.0 { 0.0 } else { 1.0 };
        Push { gain: GlidingValue::new(gain), share: GlidingValue::new(share) }
    }

    /// The push with an edit's move left as given.
    #[inline]
    pub(crate) fn now(&self, edit_left: f64) -> PushNow {
        PushNow { gain: self.gain.value(edit_left), share: self.share.value(edit_left) }
    }

    /// Glide from where the push an edit replaces stood, with as much of that edit's move left.
    pub(crate) fn glide_from(&mut self, old: &Push, left: f64) {
        self.gain.glide_from(old.gain, left);
        self.share.glide_from(old.share, left);
    }
}

/// A sound pushed into a part through a curve that keeps a full-scale sample at full scale.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct DrivenInput {
    curve: SmoothTanh,
    push: f64,
    full_scale: f64,
}

impl DrivenInput {
    #[inline]
    pub(crate) fn process(&mut self, input: f64, push: PushNow) -> f64 {
        let PushNow { gain, share } = push;
        if share == 0.0 {
            return input;
        }
        if gain != self.push {
            self.push = gain;
            self.full_scale = gain.tanh();
        }
        let shaped = self.curve.process(input * gain) / self.full_scale;
        if share == 1.0 {
            return shaped;
        }
        input + (shaped - input) * share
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
                ((input + previous) / 2.0).tanh()
            } else {
                (log_cosh(input) - log_cosh(previous)) / span
            };
            assert_eq!(curve.process(input), average, "from {previous} to {input}");
            previous = input;
        }
    }
}
