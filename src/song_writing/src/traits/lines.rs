// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The places and lengths a line of a bar is written with, and the bars that players of several kinds play: a
//! chord held, struck twice or on every beat, and a root held. Every line is a recipe, judgment until it is
//! measured.

use crate::band::{hit, HitTone, Way};
use crate::touch::Touch;

/// Eighth-note places in a bar.
pub(super) const ONE: usize = 0;
pub(super) const ONE_AND: usize = 1;
pub(super) const TWO: usize = 2;
pub(super) const TWO_AND: usize = 3;
pub(super) const THREE: usize = 4;
pub(super) const THREE_AND: usize = 5;
pub(super) const FOUR: usize = 6;
pub(super) const FOUR_AND: usize = 7;
/// Lengths in eighths.
pub(super) const EIGHTH: usize = 1;
pub(super) const QUARTER: usize = 2;
pub(super) const DOTTED_QUARTER: usize = 3;
pub(super) const HALF: usize = 4;
pub(super) const WHOLE: usize = 8;

/// A chord held through the bar.
pub(super) const TRIAD_HELD_BAR: Way =
    Way { hits: &[hit(ONE, WHOLE, HitTone::Triad, Touch::Plain)] };

/// A chord an octave up held through the bar, struck harder.
pub(super) const HIGH_TRIAD_HELD_BAR: Way =
    Way { hits: &[hit(ONE, WHOLE, HitTone::HighTriad, Touch::Accent)] };

/// A chord held for half the bar and struck again on three.
pub(super) const TRIAD_HALVES_BAR: Way = Way {
    hits: &[
        hit(ONE, HALF, HitTone::Triad, Touch::Accent),
        hit(THREE, HALF, HitTone::Triad, Touch::Plain),
    ],
};

/// The chord on every beat: the retired templates' "organ held", which strikes it in quarters.
pub(super) const TRIAD_QUARTERS_BAR: Way = Way {
    hits: &[
        hit(ONE, QUARTER, HitTone::Triad, Touch::Accent),
        hit(TWO, QUARTER, HitTone::Triad, Touch::Plain),
        hit(THREE, QUARTER, HitTone::Triad, Touch::Accent),
        hit(FOUR, QUARTER, HitTone::Triad, Touch::Plain),
    ],
};

/// The root held through the bar.
pub(super) const ROOT_HELD_BAR: Way = Way { hits: &[hit(ONE, WHOLE, HitTone::Root, Touch::Plain)] };

/// One short chord on the first beat, the rest of the bar left open.
pub(super) const CHORD_ON_ONE_BAR: Way =
    Way { hits: &[hit(ONE, EIGHTH, HitTone::Triad, Touch::Accent)] };
