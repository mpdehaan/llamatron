// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The moving-coil microphone in front of a speaker's cone, and its place from the cone's middle to its edge.

use crate::dsp::first_order_shelf::{FirstOrderShelf, ShelfCorners};
use crate::dsp::{decibel_gain, Biquad};

/// From where on only the middle of the cone sends sound straight ahead, and how far that has fallen at the edge.
const BEAMING_HERTZ: f64 = 2_200.0;
const EDGE_DECIBELS: f64 = -12.0;
/// What the nearness of the cone lifts: under which frequency, by how much, and how much less at the edge.
const NEAR_HERTZ: f64 = 200.0;
const NEAR_DECIBELS: f64 = 4.0;
const NEAR_EDGE_DECIBELS: f64 = 1.0;
/// The microphone's own rise, and from where its top falls.
const RISE_HERTZ: f64 = 5_000.0;
const RISE_QUALITY: f64 = 1.0;
const RISE_DECIBELS: f64 = 4.0;
const TOP_HERTZ: f64 = 12_000.0;

/// The microphone as it plays, at the sample rate.
pub(crate) struct Microphone {
    rate: f64,
    beaming: FirstOrderShelf,
    nearness: FirstOrderShelf,
    near_gain: f64,
    rise: Biquad,
    top: Biquad,
}

/// The shelf of the highs that the cone's middle alone sends, at a place.
fn beaming(place: f64, rate: f64) -> FirstOrderShelf {
    let zero_hertz = BEAMING_HERTZ / decibel_gain(EDGE_DECIBELS * place);
    FirstOrderShelf::new(ShelfCorners { zero_hertz, pole_hertz: BEAMING_HERTZ }, rate)
}

/// The lift of the lows at a place, in decibels.
fn near_decibels(place: f64) -> f64 {
    NEAR_DECIBELS - NEAR_EDGE_DECIBELS * place
}

/// The shelf of the lows at a place, of unit gain at 0 Hz.
fn nearness(place: f64, rate: f64) -> FirstOrderShelf {
    let zero_hertz = NEAR_HERTZ * decibel_gain(near_decibels(place));
    FirstOrderShelf::new(ShelfCorners { zero_hertz, pole_hertz: NEAR_HERTZ }, rate)
}

impl Microphone {
    /// The microphone at a place from the cone's middle, 0, to its edge, 1, at a rate.
    pub(crate) fn new(place: f64, rate: f64) -> Microphone {
        Microphone {
            rate,
            beaming: beaming(place, rate),
            nearness: nearness(place, rate),
            near_gain: decibel_gain(near_decibels(place)),
            rise: Biquad::peaking(RISE_HERTZ, RISE_QUALITY, RISE_DECIBELS, rate),
            top: Biquad::first_order_low_pass(TOP_HERTZ, rate),
        }
    }

    /// Moves the microphone. What its filters store stays.
    pub(crate) fn set_place(&mut self, place: f64) {
        let mut beaming = beaming(place, self.rate);
        beaming.carry(&self.beaming);
        self.beaming = beaming;
        let mut nearness = nearness(place, self.rate);
        nearness.carry(&self.nearness);
        self.nearness = nearness;
        self.near_gain = decibel_gain(near_decibels(place));
    }

    /// One sample of the sound in front of the cone to what the microphone gives.
    #[inline]
    pub(crate) fn process(&mut self, sound: f64) -> f64 {
        let near = self.nearness.process(sound) * self.near_gain;
        self.top.process(self.rise.process(self.beaming.process(near)))
    }

    /// Flushes states too small to hear, and clears each that is not a number.
    pub(crate) fn flush(&mut self) {
        self.rise.flush();
        self.top.flush();
    }

    /// Goes on from the states of the microphone that an edit replaces.
    pub(crate) fn carry(&mut self, from: &Microphone) {
        self.beaming.carry(&from.beaming);
        self.nearness.carry(&from.nearness);
        self.rise.carry(&from.rise);
        self.top.carry(&from.top);
    }

    /// Back to rest.
    pub(crate) fn reset(&mut self) {
        self.beaming.reset();
        self.nearness.reset();
        self.rise.reset();
        self.top.reset();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dsp::testing::{level_change, RATE};

    /// Nearness lifts the lows by 4 dB at the cone's middle and by 3 dB at its edge, and the highs fall toward the edge.
    #[test]
    fn the_microphones_place_changes_the_lows_and_the_highs() {
        let level = |place: f64, hertz: f64| {
            let mut microphone = Microphone::new(place, RATE);
            level_change(hertz, 1.0, |sample| microphone.process(sample))
        };
        let (low, high, near) = (20.0, 4_000.0, 0.3);
        let lifts = [(0.0, 4.0), (1.0, 3.0)];
        for (place, wanted) in lifts {
            let found = level(place, low);
            assert!((found - wanted).abs() < near, "at {place}: {found}");
        }
        let fall = level(0.0, high) - level(1.0, high);
        let (least, most) = (5.0, 12.0);
        assert!(fall > least && fall < most, "{fall} dB");
    }
}
