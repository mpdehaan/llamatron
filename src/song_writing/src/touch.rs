// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! How a note or a drum is struck: accented, plainly, softly, or muted short, as a guitarist's palm mutes a chug.

use llamatron_math::Rational;

/// How hard a stroke is, and whether it is muted short.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Touch {
    Accent,
    Plain,
    Soft,
    Ghost,
    Muted,
}

/// How hard each touch strikes.
const ACCENT_VELOCITY: i64 = 100;
const PLAIN_VELOCITY: i64 = 90;
const SOFT_VELOCITY: i64 = 80;
const GHOST_VELOCITY: i64 = 40;
const MUTED_VELOCITY: i64 = 90;
/// How long a muted note sounds, as a pattern's Gate row writes it: a sixteenth, half an eighth.
pub(crate) const MUTED_GATE: Rational = Rational::from_lowest_terms(1, 16);

impl Touch {
    pub(crate) fn velocity(self) -> i64 {
        match self {
            Touch::Accent => ACCENT_VELOCITY,
            Touch::Plain => PLAIN_VELOCITY,
            Touch::Soft => SOFT_VELOCITY,
            Touch::Ghost => GHOST_VELOCITY,
            Touch::Muted => MUTED_VELOCITY,
        }
    }

    pub(crate) fn is_muted(self) -> bool {
        self == Touch::Muted
    }
}

/// A drum's bar, each step struck with a touch or left silent: eight eighths, or the steps of the subgenre's grid where
/// it is written on the grid itself.
pub type TouchBar = &'static [Option<Touch>];

/// The marks a drum bar is written with in a subgenre's file: loud, plain, soft, a ghost note, and silent.
pub(crate) const L: Option<Touch> = Some(Touch::Accent);
pub(crate) const P: Option<Touch> = Some(Touch::Plain);
pub(crate) const S: Option<Touch> = Some(Touch::Soft);
pub(crate) const G: Option<Touch> = Some(Touch::Ghost);
pub(crate) const N: Option<Touch> = None;
