// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A sound's power as the ear weighs it, the bass less and the treble more, for the parts that match their loudness.

use super::first_order_shelf::{FirstOrderShelf, ShelfCorners};
use super::flushed;
use super::one_pole::OnePoleHighpass;

const TREBLE: ShelfCorners = ShelfCorners {
    zero_hertz: 1_000.0,
    pole_hertz: 1_600.0,
};
const BASS_HERTZ: f64 = 90.0;

pub struct Ear {
    treble: FirstOrderShelf,
    bass: OnePoleHighpass,
    pub power: f64,
}

impl Ear {
    pub fn new(rate: f64) -> Ear {
        Ear {
            treble: FirstOrderShelf::new(TREBLE, rate),
            bass: OnePoleHighpass::new(BASS_HERTZ, rate),
            power: 0.0,
        }
    }

    /// The power follows each sample's by a share of the way.
    #[inline]
    pub fn hear(&mut self, sample: f64, share: f64) {
        let weighted = self.bass.process(self.treble.process(sample));
        self.power = flushed(self.power + (weighted * weighted - self.power) * share);
    }
}
