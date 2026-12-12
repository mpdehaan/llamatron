// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A band player's Accompaniment in keys/band mode for one state: the held chord the player's Musician leaves on each
//! bar is played as the state's style, a piano's boom-chick or a bass's walk. No Chords from is set, so the figure is
//! built from the chord the Musician moved the held chord onto, and the notes are moved onto the chords only once.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_model::file::constants::file_format::AccompanimentStyle;
use llamatron_model::objects::generators::accompaniment::{AccompanimentMode, MODE, STYLE};
use llamatron_model::objects::generators::constants::generators::ACCOMPANIMENT;
use llamatron_model::objects::generators::GeneratorSettings;

use crate::band::{Intensity, KeysBandStyle, STATES};

/// The Accompaniment of each state that has a style, with its state.
pub(crate) fn keys_band_accompaniments(
    keys_band: &KeysBandStyle,
) -> Vec<(Intensity, GeneratorSettings)> {
    let mut found = Vec::new();
    for state in STATES {
        let Some(style) = keys_band.style_in(state) else {
            continue;
        };
        if let Some(accompaniment) = accompaniment_for(style) {
            found.push((state, accompaniment));
        }
    }
    found
}

/// The Accompaniment that plays a style, or None where the Accompaniment is not offered.
fn accompaniment_for(style: AccompanimentStyle) -> Option<GeneratorSettings> {
    let mut accompaniment = GeneratorSettings::of_kind(ACCOMPANIMENT)?;
    accompaniment.set(&MODE, Some(AccompanimentMode::KeysBand)).ok()?;
    accompaniment.set(&STYLE, Some(style.word())).ok()?;
    Some(accompaniment)
}
