// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The field of a Chords' progression, which shows its Roman numerals and opens its editor.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_model::file::constants::file_format::ChordQualityWords;
use llamatron_model::objects::choices::accidental_sign::accidental_mark;
use llamatron_model::objects::choices::chord_quality::quality_mark;
use llamatron_model::objects::generators::chords::{self, PROGRESSION};
use llamatron_model::objects::song;
use llamatron_music_theory::numeral::ROMAN_NUMERALS;
use llamatron_session::music::numerals::{
    half_steps_above, triad_quality, FIFTH_STEPS, THIRD_STEPS,
};
use llamatron_session::music::patterns::scale_half_steps;

use crate::fields::field::Field;
use crate::pages::generators::chords_editor::ChordsEditor;
use crate::pages::generators::generator_ref::GeneratorRef;
use crate::pages::one_row_editor::OneRowEditor;
use crate::prelude::*;

const MAJOR_SHAPE: [i64; 7] = [0, 2, 4, 5, 7, 9, 11];
fn roman_numeral(shape: &[i64], degree: i64, accidental: Option<&str>) -> String {
    let has_accidental = accidental.is_some_and(|accidental| !accidental.is_empty());
    let place = if has_accidental { 0 } else { (degree - 1).rem_euclid(shape.len() as i64) };
    let third = half_steps_above(shape, place, THIRD_STEPS);
    let fifth = half_steps_above(shape, place, FIFTH_STEPS);
    let quality = triad_quality(third, fifth);
    let numerals = ROMAN_NUMERALS.len() as i64;
    let mut numeral = ROMAN_NUMERALS[(degree - 1).rem_euclid(numerals) as usize].to_string();
    if quality == ChordQualityWords::MINOR || quality == ChordQualityWords::DIMINISHED {
        numeral = numeral.to_lowercase();
    }
    let sign = accidental_mark(accidental);
    let quality_mark = quality_mark(quality);
    format!("{sign}{numeral}{quality_mark}")
}

fn degrees_shape(app: &App) -> Vec<i64> {
    let Some(scale) = app.session.document.song().own(&song::SCALE) else {
        return MAJOR_SHAPE.to_vec();
    };
    let shape = scale_half_steps(app.session.document.setlist(), &scale);
    if shape.is_empty() {
        return MAJOR_SHAPE.to_vec();
    }
    shape
}

/// A Chords' progression shown as its Roman numerals, ENTER opening its editor on a generator of the set.
pub(crate) fn progression_field(app: &App, generator_ref: &GeneratorRef) -> Field {
    let shape = degrees_shape(app);
    let settings = generator_ref.settings(&app.session.document);
    let degrees = settings.as_ref().map_or_else(Vec::new, chords::progression_chords);
    let accidentals =
        settings.map_or_else(Vec::new, |settings| chords::accidentals(&settings, degrees.len()));
    let mut numerals = Vec::new();
    for (degree, accidental) in degrees.into_iter().zip(accidentals) {
        numerals.push(roman_numeral(&shape, degree, accidental.as_deref()));
    }
    let shown = numerals.join(marks::MSG_NUMERALS_SEPARATOR);
    let opened = generator_ref.clone();
    Field::opener(PROGRESSION.label(), &shown).on_open(move |app| open_progression(app, &opened))
}

/// Opens a Chords' progression editor; a built-in Chords opens none.
fn open_progression(app: &mut App, generator_ref: &GeneratorRef) {
    let GeneratorRef::Named { section, name } = generator_ref else {
        return;
    };
    let editor = ChordsEditor { section, name: name.clone(), edited_row: 0 };
    app.show_page(Box::new(OneRowEditor::new(editor)));
}
