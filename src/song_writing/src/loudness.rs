// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The most a made song's loudness changes, in decibels as the ear weighs them, the same in every style and at every
//! Contrast: a song's sections differ by who plays and what they play, and in volume only some. And how much harder a
//! player strikes in each state, so that its four states span three small steps.

use crate::band::{Intensity, STATE_COUNT};

/// The most from the last two bars of a section to the first two of the next, up or down.
pub const MOST_CHANGE_AT_A_JOIN: f64 = 4.0;
/// The most from a song's quietest section to its loudest.
pub const MOST_CHANGE_OVER_A_SONG: f64 = 6.0;
/// The most a bridge is under the section before it.
pub const MOST_BRIDGE_DROP: f64 = 4.0;

/// The hardest stroke a pattern writes, in velocity.
const HARDEST_STROKE: i64 = 127;
/// One step of a player's loudness, in velocity: under a decibel.
const LOUDNESS_STEP: i64 = 4;
/// The steps each state is over the main one, quiet to peak.
const STATE_STEPS: [i64; STATE_COUNT] = [-1, 0, 1, 2];

/// How much harder than written a player strikes in a state, in velocity.
pub(crate) fn state_loudness(state: Intensity) -> i64 {
    STATE_STEPS[state.index()] * LOUDNESS_STEP
}

/// A velocity made harder by some amount, or softer by one under zero, as far as MIDI goes.
pub(crate) fn struck_harder(velocity: i64, by: i64) -> i64 {
    (velocity + by).clamp(1, HARDEST_STROKE)
}
