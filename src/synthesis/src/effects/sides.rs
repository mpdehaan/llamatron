// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Which side of the sound an analog effect's parts play, and how a side's parts differ from what the page sets, as
//! the two halves of a real stereo unit differ by their parts' tolerances.

use crate::dsp::{DECIBELS_A_DECADE, DECIBEL_BASE};

/// The side an effect's parts play: the middle of a sound that is still mono, or one side of a stereo one.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Side {
    #[default]
    Middle,
    Left,
    Right,
}

/// What a side's noises' seeds are moved by, so that the right side's are its own.
const RIGHT_SEED: u64 = 1;
/// A side's share of a part's spread, the left above the page's setting and the right below.
const SIDE_SHARE: f64 = 0.5;

impl Side {
    /// The side's share of a part's spread: the left half the spread above the page's setting and the right half
    /// below, so that their average is the page's sound; the middle none.
    pub(crate) fn share(self) -> f64 {
        match self {
            Side::Middle => 0.0,
            Side::Left => SIDE_SHARE,
            Side::Right => -SIDE_SHARE,
        }
    }

    /// A part's value on this side, spread by a fraction of it, such as a corner's 2%.
    pub(crate) fn spread(self, value: f64, fraction: f64) -> f64 {
        value * (1.0 + self.share() * fraction)
    }

    /// A level on this side, spread by some decibels, as a gain.
    pub(crate) fn spread_level(self, decibels: f64) -> f64 {
        DECIBEL_BASE.powf(self.share() * decibels / DECIBELS_A_DECADE)
    }

    /// Whether its noises are another side's, as the left's are the middle's, so that a noise may go on from the
    /// other's draws; the right's are its own.
    pub(crate) fn shares_noises(self, other: Side) -> bool {
        self.seed_offset() == other.seed_offset()
    }

    /// What its noises' seeds are moved by.
    pub(crate) fn seed_offset(self) -> u64 {
        match self {
            Side::Right => RIGHT_SEED,
            Side::Middle | Side::Left => 0,
        }
    }
}
