// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! How a note or a drum is struck: accented, plainly, softly, or muted short, as a guitarist's palm mutes a chug.

use crate::subgenre::EIGHTHS_IN_A_BAR;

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
const ACCENT_VELOCITY: i64 = 112;
const PLAIN_VELOCITY: i64 = 98;
const SOFT_VELOCITY: i64 = 80;
const GHOST_VELOCITY: i64 = 52;
const MUTED_VELOCITY: i64 = 94;
/// How long a muted note sounds, as a pattern's Gate row writes it: a sixteenth, half an eighth.
pub const MUTED_GATE: &str = "1/16";

impl Touch {
    pub fn velocity(self) -> i64 {
        match self {
            Touch::Accent => ACCENT_VELOCITY,
            Touch::Plain => PLAIN_VELOCITY,
            Touch::Soft => SOFT_VELOCITY,
            Touch::Ghost => GHOST_VELOCITY,
            Touch::Muted => MUTED_VELOCITY,
        }
    }

    pub fn is_muted(self) -> bool {
        self == Touch::Muted
    }
}

/// The eighths of a bar in four, each struck with a touch or left silent: a drum's bar.
pub type Beats = [Option<Touch>; EIGHTHS_IN_A_BAR];

/// The marks a drum bar is written with in a subgenre's file: loud, plain, soft, a ghost note, and silent.
pub const L: Option<Touch> = Some(Touch::Accent);
pub const P: Option<Touch> = Some(Touch::Plain);
pub const S: Option<Touch> = Some(Touch::Soft);
pub const G: Option<Touch> = Some(Touch::Ghost);
pub const N: Option<Touch> = None;
