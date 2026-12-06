// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Accompaniment generator, which turns a clip's chords into a part under the tune: in guitar mode as a guitar
//! plays them, fretted and struck or strummed, and in keys/band mode as one of the figures keyboard players and bands
//! build from a chord.

pub mod guitar;
pub mod keys_band;

use llamatron_model::file::data::Data;
use llamatron_names::file_format::AccompanimentSetting;
use llamatron_names::generator_names;

/// How an Accompaniment plays a clip, from its Mode and, in guitar mode, its Guitar mode.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Technique {
    /// Fretted and struck as a guitar plays, in guitar mode.
    Guitar,
    /// The clip's chords left as written and strummed at the very end, in guitar mode.
    Strum,
    /// The style's figure built from each chord, in keys/band mode.
    KeysBand,
}

impl Technique {
    /// How an Accompaniment's settings say it plays; guitar mode, fretted and struck, where they say nothing.
    pub fn of(settings: &Data) -> Technique {
        let chosen = |name: &str| {
            settings
                .get(name)
                .filter(|value| !value.is_null())
                .map(Data::as_written)
        };
        if chosen(AccompanimentSetting::MODE).as_deref() == Some(generator_names::KEYS_BAND) {
            return Technique::KeysBand;
        }
        if chosen(AccompanimentSetting::GUITAR_MODE).as_deref() == Some(generator_names::STRUM) {
            return Technique::Strum;
        }
        Technique::Guitar
    }
}
