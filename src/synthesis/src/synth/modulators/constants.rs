// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The names a Modulators slot's types give the Mod Matrix, each after the slot's own name, such as `lfo1`: an LFO's
//! rate, and a Snail's outputs and weightings.

use llamatron_math::Rational;

pub(crate) const RATE: &str = "_rate";
pub(crate) const SLOW_X: &str = "_slow_x";
pub(crate) const SLOW_Y: &str = "_slow_y";
pub(crate) const SLOW_Z: &str = "_slow_z";
pub(crate) const SLOWER_X: &str = "_slower_x";
pub(crate) const SLOWER_Y: &str = "_slower_y";
pub(crate) const SLOWER_Z: &str = "_slower_z";
pub(crate) const SLOWEST_X: &str = "_slowest_x";
pub(crate) const SLOWEST_Y: &str = "_slowest_y";
pub(crate) const SLOWEST_Z: &str = "_slowest_z";
pub(crate) const SLOW: &str = "_slow";
pub(crate) const SLOWER: &str = "_slower";
/// The divisions of the beat a Tempo LFO's cycle lasts that are whole bars, in whole notes, longest first.
pub(crate) const BAR_DIVISIONS: [Rational; 5] = [
    Rational::whole(16),
    Rational::whole(8),
    Rational::whole(4),
    Rational::whole(2),
    Rational::whole(1),
];
