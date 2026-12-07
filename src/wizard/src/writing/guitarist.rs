// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A guitarist's Accompaniment for one state: the held chord a guitar's way writes is played on the strings
//! in the state's bar of strokes, placed on the subgenre's grid a cell a step, fingered as a hand plays it, each strum as wide and as loose as the
//! subgenre's guitarist; the strings ring on unless the bar mutes them.

use llamatron_model::file::data::Data;
use llamatron_model::objects::named::GeneratorSettings;
use llamatron_names::file_format::{AccompanimentSetting, Stroke};
use llamatron_names::generator_names::{ACCOMPANIMENT, GUITAR};

use crate::band::{GuitarStyle, State, StrokeBar, STATES};
use crate::grid::Grid;

/// The Accompaniment of each state that strums, with its state, its bar of eighths placed on a grid.
pub fn guitar_accompaniments(guitar: &GuitarStyle, grid: Grid) -> Vec<(State, GeneratorSettings)> {
    let mut found = Vec::new();
    for state in STATES {
        let Some(bar) = guitar.bar_in(state) else {
            continue;
        };
        if let Some(accompaniment) = accompaniment_for(guitar, bar, grid) {
            found.push((state, accompaniment));
        }
    }
    found
}

/// The Accompaniment that plays a state's bar of strokes on a grid, a cell a step, or None where the Accompaniment
/// is not offered.
fn accompaniment_for(
    guitar: &GuitarStyle,
    bar: &StrokeBar,
    grid: Grid,
) -> Option<GeneratorSettings> {
    let mut accompaniment = GeneratorSettings::of_kind(ACCOMPANIMENT)?;
    let strokes: Vec<Data> = strokes_on(bar, grid).into_iter().map(Data::text).collect();
    let rings = !bar.contains(&Stroke::MUTE);
    accompaniment.set_written(AccompanimentSetting::MODE, Some(Data::text(GUITAR)));
    accompaniment.set_written(AccompanimentSetting::SHAPE, Some(Data::Bool(true)));
    accompaniment.set_written(AccompanimentSetting::STROKES, Some(Data::Bool(true)));
    accompaniment.set_written(AccompanimentSetting::BAR, Some(Data::List(strokes)));
    accompaniment.set_written(
        AccompanimentSetting::CELL,
        Some(Data::text(grid.step_length())),
    );
    accompaniment.set_written(AccompanimentSetting::LET_RING, Some(Data::Bool(rings)));
    accompaniment.set_written(
        AccompanimentSetting::SPREAD,
        Some(Data::whole(guitar.spread)),
    );
    accompaniment.set_written(
        AccompanimentSetting::LOOSE_TIMING,
        Some(Data::whole(guitar.loose_timing)),
    );
    Some(accompaniment)
}

/// A bar of strokes in eighths placed on a grid, each stroke on its eighth's step and nothing between.
fn strokes_on(bar: &StrokeBar, grid: Grid) -> Vec<&'static str> {
    let mut strokes = vec![Stroke::NOTHING; grid.steps_in_a_bar()];
    for (eighth, stroke) in bar.iter().enumerate() {
        strokes[grid.step_of_eighth(eighth)] = stroke;
    }
    strokes
}
