// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A shelf of one pole and one zero, each at its own frequency whatever the rate.

use std::f64::consts::TAU;

use super::flushed;

/// Where a shelf begins and ends. Turned round, it undoes itself exactly.
#[derive(Clone, Copy)]
pub struct ShelfCorners {
    pub zero_hertz: f64,
    pub pole_hertz: f64,
}

impl ShelfCorners {
    pub fn turned_round(self) -> ShelfCorners {
        ShelfCorners {
            zero_hertz: self.pole_hertz,
            pole_hertz: self.zero_hertz,
        }
    }
}

/// A shelf of unit gain at 0 Hz.
pub struct FirstOrderShelf {
    zero: f64,
    pole: f64,
    gain: f64,
    last_input: f64,
    last: f64,
}

impl FirstOrderShelf {
    pub fn new(corners: ShelfCorners, rate: f64) -> FirstOrderShelf {
        let place = |hertz: f64| (-TAU * hertz / rate).exp();
        let (zero, pole) = (place(corners.zero_hertz), place(corners.pole_hertz));
        FirstOrderShelf {
            zero,
            pole,
            gain: (1.0 - pole) / (1.0 - zero),
            last_input: 0.0,
            last: 0.0,
        }
    }

    pub fn reset(&mut self) {
        self.last_input = 0.0;
        self.last = 0.0;
    }

    #[inline]
    pub fn process(&mut self, input: f64) -> f64 {
        self.last =
            flushed(self.gain * (input - self.zero * self.last_input) + self.pole * self.last);
        self.last_input = input;
        self.last
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dsp::testing::{decibels, sine, RATE, SECOND, TENTH_SECOND};

    #[test]
    fn a_shelf_turned_round_undoes_it_exactly() {
        let (zero_hertz, pole_hertz) = (2_000.0, 6_300.0);
        let corners = ShelfCorners {
            zero_hertz,
            pole_hertz,
        };
        let mut added = FirstOrderShelf::new(corners, RATE);
        let mut undone = FirstOrderShelf::new(corners.turned_round(), RATE);
        let (hertz, exact) = (5_000.0, 0.001);
        let (mut before, mut after) = (0.0, 0.0);
        for place in 0..SECOND {
            let sample = sine(hertz, 1.0, place);
            let out = undone.process(added.process(sample));
            if place >= TENTH_SECOND {
                before += sample * sample;
                after += out * out;
            }
        }
        let change = decibels((after / before).sqrt());
        assert!(change.abs() < exact, "{change}");
    }
}
