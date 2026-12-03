// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The filters around the converters: a steep low pass at 8 kHz, and an emphasis of the highs that is undone afterward.

use std::f64::consts::TAU;

use crate::dsp::{flushed, Biquad};

const PAIRS: usize = 3;
const REAL_POLE_HERTZ: f64 = 3_954.14;
/// Each pair's pole, its real and imaginary parts, and its null, in hertz.
const POLES: [(f64, f64); PAIRS] = [
    (2_947.92, 4_798.98),
    (1_385.15, 7_332.0),
    (371.49, 8_215.47),
];
const NULLS: [f64; PAIRS] = [19_120.0, 11_815.0, 10_240.0];
const EMPHASIS_ZERO_HERTZ: f64 = 2_000.0;
const EMPHASIS_POLE_HERTZ: f64 = 6_300.0;

/// A seven-pole elliptic low pass, each pole and null at its own frequency whatever the rate.
pub(super) struct Elliptic {
    pairs: [Biquad; PAIRS],
    share: f64,
    state: f64,
}

impl Elliptic {
    pub(super) fn new(rate: f64) -> Elliptic {
        Elliptic {
            pairs: std::array::from_fn(|index| pair(POLES[index], NULLS[index], rate)),
            share: 1.0 - (-TAU * REAL_POLE_HERTZ / rate).exp(),
            state: 0.0,
        }
    }

    pub(super) fn reset(&mut self) {
        self.state = 0.0;
        for pair in self.pairs.iter_mut() {
            pair.reset();
        }
    }

    #[inline]
    pub(super) fn process(&mut self, input: f64) -> f64 {
        self.state = flushed(self.state + (input - self.state) * self.share);
        let mut out = self.state;
        for pair in self.pairs.iter_mut() {
            out = pair.process(out);
        }
        out
    }
}

/// A pole pair and its null, of unit gain at 0 Hz.
fn pair((real, imaginary): (f64, f64), null: f64, rate: f64) -> Biquad {
    let radius = (-TAU * real / rate).exp();
    let a1 = -2.0 * radius * (TAU * imaginary / rate).cos();
    let a2 = radius * radius;
    let turn = -2.0 * (TAU * null / rate).cos();
    let gain = (1.0 + a1 + a2) / (1.0 + turn + 1.0);
    Biquad {
        b0: gain,
        b1: gain * turn,
        b2: gain,
        a1,
        a2,
        s1: 0.0,
        s2: 0.0,
    }
}

#[derive(Clone, Copy)]
pub(super) enum Emphasis {
    Added,
    Undone,
}

/// The emphasis of the highs, or what undoes it.
pub(super) struct Shelf {
    zero: f64,
    pole: f64,
    gain: f64,
    last_input: f64,
    last: f64,
}

impl Shelf {
    pub(super) fn new(emphasis: Emphasis, rate: f64) -> Shelf {
        let place = |hertz: f64| (-TAU * hertz / rate).exp();
        let (zero, pole) = match emphasis {
            Emphasis::Added => (place(EMPHASIS_ZERO_HERTZ), place(EMPHASIS_POLE_HERTZ)),
            Emphasis::Undone => (place(EMPHASIS_POLE_HERTZ), place(EMPHASIS_ZERO_HERTZ)),
        };
        Shelf {
            zero,
            pole,
            gain: (1.0 - pole) / (1.0 - zero),
            last_input: 0.0,
            last: 0.0,
        }
    }

    pub(super) fn reset(&mut self) {
        self.last_input = 0.0;
        self.last = 0.0;
    }

    #[inline]
    pub(super) fn process(&mut self, input: f64) -> f64 {
        self.last =
            flushed(self.gain * (input - self.zero * self.last_input) + self.pole * self.last);
        self.last_input = input;
        self.last
    }
}

#[cfg(test)]
mod tests {
    use std::f64::consts::FRAC_1_SQRT_2;

    use super::*;
    use crate::dsp::testing::{decibels, rms, sine, RATE, SECOND, TENTH_SECOND};

    fn level(mut process: impl FnMut(f64) -> f64, hertz: f64) -> f64 {
        let played: Vec<f32> = (0..SECOND)
            .map(|place| process(sine(hertz, 1.0, place)) as f32)
            .collect();
        let full = FRAC_1_SQRT_2;
        decibels(rms(&played[TENTH_SECOND..]) / full)
    }

    #[test]
    fn the_band_is_flat_to_7_khz_and_stopped_past_10_khz() {
        let (low, high, above, flat, stopped) = (500.0, 7_000.0, 10_300.0, 1.2, -35.0);
        let through = |hertz: f64| {
            let mut filter = Elliptic::new(RATE);
            level(|sample| filter.process(sample), hertz)
        };
        assert!(through(low).abs() < flat, "{}", through(low));
        assert!(through(high).abs() < flat, "{}", through(high));
        assert!(through(above) < stopped, "{}", through(above));
    }

    #[test]
    fn the_emphasis_is_undone_exactly() {
        let mut added = Shelf::new(Emphasis::Added, RATE);
        let mut undone = Shelf::new(Emphasis::Undone, RATE);
        let (hertz, exact) = (5_000.0, 0.001);
        let both = level(|sample| undone.process(added.process(sample)), hertz);
        assert!(both.abs() < exact, "{both}");
    }
}
