// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! How the hand comes to rest on the strings of the Guitar once no note is down: how far it is on them at a moment, and
//! in how long it is wholly on them for its mode's lowest string to be heard for its Ring time.

use crate::dsp::SQUARED;

/// How many seconds longer the hand takes to come to rest for each second longer that a string is heard, where the hand
/// is wholly on the string before the string is gone: the string loses a third as much while the hand comes down by the
/// square of the time as it loses in the same time under the whole hand, which gives 1.5, and 1.6 is read from the
/// program.
const REST_A_SECOND_HEARD: f64 = 1.6;

/// How long a hand that comes to rest leaves the open lowest string of a mode to be heard, to 40 dB softer by ear, all
/// in seconds: for how long where it comes down at once; from how long on the string is gone before the hand is wholly on
/// it; and, there, one time heard, the time in which the hand comes to rest for it, and the power by which the one
/// follows the other. The numbers are read from the program, and the power is near the three halves that a loss that
/// grows by the square of the time gives.
#[derive(Clone, Copy, Debug)]
pub(crate) struct RingLaw {
    pub(crate) at_once: f64,
    pub(crate) gone_first: f64,
    pub(crate) heard: f64,
    pub(crate) rests_in: f64,
    pub(crate) power: f64,
}

impl RingLaw {
    /// In how many seconds the hand comes to rest for the lowest string to be heard for so many.
    pub(crate) fn seconds_to_rest(&self, heard: f64) -> f64 {
        if heard < self.gone_first {
            ((heard - self.at_once) * REST_A_SECOND_HEARD).max(0.0)
        } else {
            self.rests_in * (heard / self.heard).powf(self.power)
        }
    }
}

/// How far a hand is on a string, as a share of stopping it, so many seconds after the last note ended, where it comes
/// to rest in so many: by the square of the time, so that a small gap between two notes takes nearly nothing from the
/// string.
pub(crate) fn resting_ease(since: f64, comes_to_rest_in: f64) -> f64 {
    if since < comes_to_rest_in {
        (since.max(0.0) / comes_to_rest_in).powi(SQUARED)
    } else {
        1.0
    }
}
