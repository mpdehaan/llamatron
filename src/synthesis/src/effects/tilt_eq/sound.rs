// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Tilt EQ's sound: one first-order split, its high part lifted and its low part lowered by the same gain, so that
//! the ends move by the Tilt either way and the pivot not at all.
//!
//! With G the Tilt's gain and the split's corner at the pivot times G, the filter is G s / (s + w0 G) + (1 / G) w0 G /
//! (s + w0 G) = (G s + w0) / (s + w0 G): 1 / G at the bottom, G at the top, and exactly 1 in size at the pivot w0.

use llamatron_core::editing::described::HasSettings;

use super::settings::TiltEqEffect;
use super::{MOST_DECIBELS, PIVOT, PIVOT_STEPS, STEPS_A_DECIBEL, TILT};
use crate::dsp::response::Response;
use crate::dsp::svf::{integrator_gain, OnePoleResponse, OnePoleSplit};
use crate::dsp::{DECIBELS_A_DECADE, DECIBEL_BASE};
use crate::effects::knobs::{GlidingKnobs, Knob, KNOB_COUNT};

/// The knobs the Tilt EQ turns, which the Mod Matrix moves: the Tilt from its most cut to its most lift, and the Pivot
/// across its steps, evenly in pitch.
const TURNED: [Knob; 2] = [Knob::Tilt, Knob::Pivot];

/// The Tilt EQ: its split, its knobs gliding, and what they make of it.
pub(crate) struct TiltEq {
    split: OnePoleSplit,
    knobs: GlidingKnobs,
    rate: f64,
    /// The Tilt as a gain, and the split's integrator gain at its corner.
    gain: f64,
    corner: f64,
}

/// The decibels of a place across the Tilt's turn, from its most cut at 0 to its most lift at 1.
fn decibels_at(place: f64) -> f64 {
    let most = MOST_DECIBELS as f64;
    (2.0 * place - 1.0) * most
}

impl TiltEq {
    /// The Tilt EQ from its object, at a sample rate.
    pub(crate) fn compiled(effect: &TiltEqEffect, rate: f64) -> TiltEq {
        let most = MOST_DECIBELS as f64;
        let decibels = effect.get(&TILT) as f64 / STEPS_A_DECIBEL as f64;
        let pivot = PIVOT_STEPS.hertz_of(effect.get(&PIVOT));
        let mut set = [0.0; KNOB_COUNT];
        set[Knob::Tilt.index()] = ((decibels + most) / (2.0 * most)).clamp(0.0, 1.0);
        set[Knob::Pivot.index()] = pivot.map_or(0.0, |hertz| PIVOT_STEPS.place_of(hertz));
        let mut eq = TiltEq {
            split: OnePoleSplit::default(),
            knobs: GlidingKnobs::standing(set, &TURNED, rate),
            rate,
            gain: 1.0,
            corner: 0.0,
        };
        eq.set_split();
        eq
    }

    /// One sample through the split, its ends tipped.
    #[inline]
    pub(crate) fn process(&mut self, input: f64) -> f64 {
        if self.knobs.is_gliding() {
            self.knobs.glide();
            self.set_split();
        }
        let split = self.split.process(input, self.corner);
        self.gain * split.high + split.low / self.gain
    }

    /// What the effect does to a steady sine of a frequency.
    pub(crate) fn response(&self, hertz: f64) -> Response {
        let split = OnePoleResponse::new(self.corner, hertz, self.rate);
        split.high * self.gain + split.low / self.gain
    }

    /// Move the Tilt and the Pivot by what the Mod Matrix moves them by, a share of their whole turn.
    pub(crate) fn move_knobs(&mut self, moved: &[f64; KNOB_COUNT]) {
        self.knobs.move_by(moved);
    }

    /// Go on from the Tilt EQ an edit replaces, gliding from where it stood.
    pub(crate) fn carry(&mut self, from: &TiltEq) {
        self.split = from.split;
        self.knobs.carry(&from.knobs);
        self.set_split();
    }

    /// Back to rest.
    pub(crate) fn reset(&mut self) {
        self.split.reset();
    }

    /// The Tilt's gain and the split's corner from where the knobs stand.
    fn set_split(&mut self) {
        let decibels = decibels_at(self.knobs.place(Knob::Tilt));
        self.gain = DECIBEL_BASE.powf(decibels / DECIBELS_A_DECADE);
        let pivot = PIVOT_STEPS.hertz_at(self.knobs.place(Knob::Pivot));
        self.corner = integrator_gain(pivot * self.gain, self.rate);
    }
}
