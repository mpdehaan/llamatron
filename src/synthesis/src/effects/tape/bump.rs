// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The play head's bump: a lift of the bass with a dip on each side of it, at the tape's speed.

use crate::dsp::response::{Response, UNCHANGED};
use crate::dsp::smoother::{GlidingValue, SETTLED};
use crate::dsp::{Biquad, DECIBELS_A_DECADE, DECIBEL_BASE};

const MOST_DECIBELS: f64 = 6.0;
const LIFT_QUALITY: f64 = 1.1;
/// The dip above the bump and the smaller lift above that, as multiples of its frequency.
const DIP_MULTIPLE: f64 = 2.1;
const RIPPLE_MULTIPLE: f64 = 3.4;
const SIDE_QUALITY: f64 = 2.2;
const DIP_SHARE: f64 = 0.28;
const RIPPLE_SHARE: f64 = 0.12;
/// Where the bass falls away under the bump.
const FLOOR_MULTIPLE: f64 = 0.42;
const FLOOR_QUALITY: f64 = 0.75;

pub(super) struct Bump {
    lift: Biquad,
    dip: Biquad,
    ripple: Biquad,
    floor: Biquad,
    /// How much of the contour is added, gliding from where an edit found it.
    amount: GlidingValue,
}

impl Bump {
    /// `amount` is the machine's bump, from none to its most.
    pub(super) fn new(hertz: f64, amount: f64, rate: f64) -> Bump {
        let lifted = DECIBEL_BASE.powf(MOST_DECIBELS * amount / DECIBELS_A_DECADE) - 1.0;
        Bump {
            lift: Biquad::band_pass(hertz, LIFT_QUALITY, rate),
            dip: Biquad::band_pass(hertz * DIP_MULTIPLE, SIDE_QUALITY, rate),
            ripple: Biquad::band_pass(hertz * RIPPLE_MULTIPLE, SIDE_QUALITY, rate),
            floor: Biquad::high_pass(hertz * FLOOR_MULTIPLE, FLOOR_QUALITY, rate),
            amount: GlidingValue::new(lifted),
        }
    }

    /// Glide its amount from where the bump an edit replaces stood, with as much of the edit's move left as given.
    pub(super) fn glide_from(&mut self, from: &Bump, left: f64) {
        self.amount.glide_from(from.amount, left);
    }

    /// Go on from the states of the bump an edit replaces, keeping its own curve.
    pub(super) fn carry(&mut self, from: &Bump) {
        self.lift.carry(&from.lift);
        self.dip.carry(&from.dip);
        self.ripple.carry(&from.ripple);
        self.floor.carry(&from.floor);
    }

    pub(super) fn reset(&mut self) {
        self.lift.reset();
        self.dip.reset();
        self.ripple.reset();
        self.floor.reset();
    }

    /// What the bump does to a steady sine of a frequency at a rate.
    pub(super) fn response(&self, hertz: f64, rate: f64) -> Response {
        let contour = self.lift.response(hertz, rate) - self.dip.response(hertz, rate) * DIP_SHARE
            + self.ripple.response(hertz, rate) * RIPPLE_SHARE;
        self.floor.response(hertz, rate) * (contour * self.amount.value(SETTLED) + UNCHANGED)
    }

    /// One sample through the bump, with an edit's move left as given.
    #[inline]
    pub(super) fn process(&mut self, input: f64, edit_left: f64) -> f64 {
        let floored = self.floor.process(input);
        let contour = self.lift.process(floored) - DIP_SHARE * self.dip.process(floored)
            + RIPPLE_SHARE * self.ripple.process(floored);
        for filter in [&mut self.lift, &mut self.dip, &mut self.ripple, &mut self.floor] {
            filter.flush();
        }
        floored + self.amount.value(edit_left) * contour
    }
}
