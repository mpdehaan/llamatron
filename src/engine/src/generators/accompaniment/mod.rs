// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Accompaniment generator, which turns a clip's chords into a part under the tune: in guitar mode as a guitar
//! plays them, fretted and struck, in strum mode strummed as written, and in keys/band mode as one of the figures
//! keyboard players and bands build from a chord.

mod clip_parts;
pub(crate) mod guitar;
#[cfg(test)]
mod guitar_over_chords_tests;
#[cfg(test)]
mod guitar_tests;
pub(crate) mod keys_band;
#[cfg(test)]
mod testing;

use llamatron_core::editing::described::HasSettings as _;
use llamatron_model::objects::generators::accompaniment::{AccompanimentMode, MODE};
use llamatron_model::objects::generators::GeneratorSettings;

/// How an Accompaniment plays a clip, from its Mode.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Technique {
    /// Fretted and struck as a guitar plays, in guitar mode.
    Guitar,
    /// The clip's chords left as written and strummed at the very end, in strum mode.
    Strum,
    /// The style's figure built from each chord, in keys/band mode.
    KeysBand,
}

impl Technique {
    /// How an Accompaniment's Mode says it plays; guitar mode, fretted and struck, where it says nothing.
    pub(crate) fn of(settings: &GeneratorSettings) -> Technique {
        match settings.get(&MODE) {
            AccompanimentMode::KeysBand => Technique::KeysBand,
            AccompanimentMode::Strum => Technique::Strum,
            AccompanimentMode::Guitar => Technique::Guitar,
        }
    }
}
