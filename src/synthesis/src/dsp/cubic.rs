// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A value read between samples by the cubic through the four around it.

/// The samples a read weighs: one before the place it falls on, the two around it, and one after.
pub(crate) const POINTS: usize = 4;
/// The weights of the nearer point in the cubic's square and its cube.
const NEAR_BEND: f64 = 2.5;
const NEAR_TURN: f64 = 1.5;

/// A value some share of the way from the second of four samples in a row to the third, by 4-point Hermite
/// interpolation: exact on a sample, and its slope steady across it.
#[inline]
pub(crate) fn between([before, near, far, after]: [f64; POINTS], share: f64) -> f64 {
    let slope = (far - before) / 2.0;
    let bend = before - near * NEAR_BEND + far * 2.0 - after / 2.0;
    let turn = (after - before) / 2.0 + (near - far) * NEAR_TURN;
    near + share * (slope + share * (bend + share * turn))
}
