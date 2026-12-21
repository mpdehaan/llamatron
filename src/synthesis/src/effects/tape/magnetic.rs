// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The tape's magnetism (../llamatron_designs/notes/synthesis/TAPE.md, 3.7): elements that each lag the sound by a reach of their own,
//! and a curve that they saturate through.

use crate::dsp::saturation::SmoothTanh;

const ELEMENTS: usize = 10;
/// How far each element lags, against a sound at the tape's full level.
const REACHES: [f64; ELEMENTS] = [0.01, 0.02, 0.04, 0.07, 0.11, 0.17, 0.26, 0.38, 0.55, 0.8];
/// How much of the magnetism follows the sound without a lag.
const REVERSIBLE: f64 = 0.8;
/// Each element's share of the rest.
const SHARE: f64 = (1.0 - REVERSIBLE) / ELEMENTS as f64;
/// The tape's slight lean, for a little of the even harmonics.
const LEAN: f64 = 0.07;

/// One side's magnetism.
pub(super) struct Magnetization {
    /// Where each element is, as far behind the sound as its reach lets it fall.
    places: [f64; ELEMENTS],
    curve: SmoothTanh,
}

impl Magnetization {
    /// Already leaning, so that it starts without a thump.
    pub(super) fn new() -> Magnetization {
        let mut curve = SmoothTanh::default();
        let _ = curve.process(LEAN);
        Magnetization { places: [0.0; ELEMENTS], curve }
    }

    pub(super) fn reset(&mut self) {
        *self = Magnetization::new();
    }

    /// Go on from where the elements of the tape an edit replaces stood, and from its curve's last sample.
    pub(super) fn carry(&mut self, from: &Magnetization) {
        self.places = from.places;
        self.curve = from.curve;
    }

    #[inline]
    pub(super) fn process(&mut self, field: f64) -> f64 {
        let mut lagging = 0.0;
        for (place, reach) in self.places.iter_mut().zip(REACHES) {
            *place = place.clamp(field - reach, field + reach);
            lagging += *place;
        }
        let magnetism = REVERSIBLE * field + SHARE * lagging;
        self.curve.process(magnetism + LEAN) - LEAN.tanh()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_way_up_and_the_way_down_differ() {
        let mut magnetic = Magnetization::new();
        let (steps, top) = (200, 0.8);
        let mut at_zero = Vec::new();
        for step in 0..=steps {
            let turn = f64::from(step) / f64::from(steps) * std::f64::consts::TAU * 2.0;
            let out = magnetic.process(top * turn.sin());
            if step > steps / 2 && (turn.sin()).abs() < 1.0 / f64::from(steps) {
                at_zero.push(out);
            }
        }
        let apart = at_zero[0] - at_zero[1];
        let least = 0.05;
        assert!(apart.abs() > least, "{at_zero:?}");
    }
}
