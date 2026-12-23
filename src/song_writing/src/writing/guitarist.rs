// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A guitarist's Accompaniment for one state: the held chord a guitar's way writes is played on the strings
//! in the state's bar of strokes, placed on the subgenre's grid a cell a step, fingered as a hand plays it, each strum as wide and as loose as the
//! subgenre's guitarist; the strings ring on unless the bar mutes them.

use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::plain::PlainValue;
use llamatron_model::file::constants::file_format::StrokeWords;
use llamatron_model::objects::generators::accompaniment::{
    AccompanimentMode, BAR, CELL, LET_RING, LOOSE_TIMING, MODE, SHAPE, SPREAD, STROKES,
};
use llamatron_model::objects::generators::constants::generators::ACCOMPANIMENT;
use llamatron_model::objects::generators::GeneratorSettings;

use crate::band::StrokeBar;
use crate::grid::RhythmGrid;
use crate::traits::rhythm::Strum;

/// The Accompaniment that plays a bar of strokes on a grid, a cell a step, each strum as wide and as loose as the
/// guitarist's, or None where the Accompaniment is not offered.
pub(super) fn guitar_accompaniment(
    bar: &StrokeBar,
    strum: Strum,
    grid: RhythmGrid,
) -> Option<GeneratorSettings> {
    let mut accompaniment = GeneratorSettings::of_kind(ACCOMPANIMENT)?;
    let strokes = strokes_on(bar, grid).into_iter().map(Data::text).collect();
    let rings = !bar.contains(&StrokeWords::MUTE);
    let set_up = [
        accompaniment.set(&MODE, Some(AccompanimentMode::Guitar)),
        accompaniment.set(&SHAPE, Some(true)),
        accompaniment.set(&STROKES, Some(true)),
        accompaniment.set(&BAR, Some(Data::List(strokes))),
        accompaniment.store(CELL.id(), &PlainValue::Text(grid.step_length().to_string())),
        accompaniment.set(&LET_RING, Some(rings)),
        accompaniment.set(&SPREAD, Some(strum.spread)),
        accompaniment.set(&LOOSE_TIMING, Some(strum.loose_timing)),
    ];
    set_up.iter().all(Result::is_ok).then_some(accompaniment)
}

/// A bar of strokes in eighths placed on a grid, each stroke on its eighth's step and nothing between.
pub(crate) fn strokes_on(bar: &StrokeBar, grid: RhythmGrid) -> Vec<&'static str> {
    let mut strokes = vec![StrokeWords::NOTHING; grid.steps_in_a_bar()];
    for (eighth, stroke) in bar.iter().enumerate() {
        strokes[grid.step_of_eighth(eighth)] = stroke;
    }
    strokes
}
