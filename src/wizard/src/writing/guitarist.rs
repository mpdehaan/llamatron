// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A guitarist's Guitarify for one state (GEN Guitarify): the held chord a guitar's way writes is played on the strings
//! in the state's bar of strokes, an eighth a cell, fingered as a hand plays it, each strum as wide and as loose as the
//! subgenre's guitarist; the strings ring on unless the bar mutes them.

use llamatron_model::file::data::Data;
use llamatron_model::objects::named::GeneratorSettings;
use llamatron_names::file_format::{GuitarifySetting, Stroke};
use llamatron_names::generator_names::{GUITAR, GUITARIFY};

use crate::band::{GuitarStyle, State, StrokeBar, STATES};

/// The length of each cell of a stroke bar, as Guitarify's Cell setting writes it: an eighth.
const CELL: &str = "1/8";

/// The Guitarify of each state that strums, with its state.
pub fn guitarifies_of(guitar: &GuitarStyle) -> Vec<(State, GeneratorSettings)> {
    let mut found = Vec::new();
    for state in STATES {
        let Some(bar) = guitar.bar_in(state) else {
            continue;
        };
        if let Some(guitarify) = guitarify_for(guitar, bar) {
            found.push((state, guitarify));
        }
    }
    found
}

/// The Guitarify that plays a state's bar of strokes, or None where Guitarify is not offered.
fn guitarify_for(guitar: &GuitarStyle, bar: &StrokeBar) -> Option<GeneratorSettings> {
    let mut guitarify = GeneratorSettings::of_kind(GUITARIFY)?;
    let strokes: Vec<Data> = bar.iter().map(|stroke| Data::text(stroke)).collect();
    let rings = !bar.contains(&Stroke::MUTE);
    guitarify.set_written(GuitarifySetting::MODE, Some(Data::text(GUITAR)));
    guitarify.set_written(GuitarifySetting::SHAPE, Some(Data::Bool(true)));
    guitarify.set_written(GuitarifySetting::STROKES, Some(Data::Bool(true)));
    guitarify.set_written(GuitarifySetting::BAR, Some(Data::List(strokes)));
    guitarify.set_written(GuitarifySetting::CELL, Some(Data::text(CELL)));
    guitarify.set_written(GuitarifySetting::LET_RING, Some(Data::Bool(rings)));
    guitarify.set_written(GuitarifySetting::SPREAD, Some(Data::whole(guitar.spread)));
    guitarify.set_written(
        GuitarifySetting::LOOSE_TIMING,
        Some(Data::whole(guitar.loose_timing)),
    );
    Some(guitarify)
}
