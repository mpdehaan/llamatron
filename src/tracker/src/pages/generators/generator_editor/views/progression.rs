// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The field of a chord progression, which shows its Roman numerals and opens its editor.

use llamatron_model::objects::generators::chords::ChordsSettings;
use llamatron_names::file_format::Quality;
use llamatron_names::pairs::lookup;
use llamatron_strings::marks;

use crate::document::settings::named_in;
use crate::fields::field::Field;
use crate::music::numerals::{half_steps_above, triad_quality, FIFTH_STEPS, THIRD_STEPS};
use crate::music::patterns::scale_half_steps;
use crate::page_core::app::App;
use crate::page_core::page::Page;
use crate::pages::generators::chords_editor::ChordsEditor;
use crate::pages::generators::generator_editor::views::View;
use crate::pages::generators::generator_editor::GeneratorFieldBuilder;
use crate::pages::generators::generator_ref::GeneratorRef;
use crate::pages::one_row_editor::OneRowEditor;
use crate::tables::generator_views::ProgressionView;

const MAJOR_SHAPE: [i64; 7] = [0, 2, 4, 5, 7, 9, 11];
pub(crate) const ROMAN_NUMERALS: [&str; 7] = ["I", "II", "III", "IV", "V", "VI", "VII"];
fn accidental_mark(accidental: Option<&str>) -> &'static str {
    let Some(accidental) = accidental else {
        return "";
    };
    lookup(marks::MSG_ACCIDENTAL_MARKS, &accidental)
        .copied()
        .unwrap_or("")
}

fn roman_numeral(shape: &[i64], degree: i64, accidental: Option<&str>) -> String {
    let has_accidental = accidental.is_some_and(|accidental| !accidental.is_empty());
    let place = if has_accidental {
        0
    } else {
        (degree - 1).rem_euclid(shape.len() as i64)
    };
    let third = half_steps_above(shape, place, THIRD_STEPS);
    let fifth = half_steps_above(shape, place, FIFTH_STEPS);
    let quality = triad_quality(third, fifth);
    let numerals = ROMAN_NUMERALS.len() as i64;
    let mut numeral = ROMAN_NUMERALS[(degree - 1).rem_euclid(numerals) as usize].to_string();
    if quality == Quality::MINOR || quality == Quality::DIMINISHED {
        numeral = numeral.to_lowercase();
    }
    let sign = accidental_mark(accidental);
    let quality_mark = named_in(marks::MSG_QUALITY_MARKS, quality);
    format!("{sign}{numeral}{quality_mark}")
}

fn degrees_shape(app: &App) -> Vec<i64> {
    let Some(scale) = app.document.song().scale_name() else {
        return MAJOR_SHAPE.to_vec();
    };
    let shape = scale_half_steps(app.document.setlist(), &scale);
    if shape.is_empty() {
        return MAJOR_SHAPE.to_vec();
    }
    shape
}

impl View for ProgressionView {
    fn fields(&'static self, builder: &mut GeneratorFieldBuilder<'_>) -> Vec<Field> {
        let shape = degrees_shape(builder.app);
        let settings = builder.settings();
        let degrees = settings.progression_chords();
        let accidentals = settings.accidentals(degrees.len());
        let mut numerals = Vec::new();
        for (degree, accidental) in degrees.into_iter().zip(accidentals) {
            numerals.push(roman_numeral(&shape, degree, accidental.as_deref()));
        }
        let shown = numerals.join(marks::MSG_NUMERALS_SEPARATOR);
        vec![Field::opener(self.label, &shown)]
    }

    fn editor(
        &self,
        _app: &mut App,
        _kind: &'static str,
        generator_ref: GeneratorRef,
    ) -> Option<Box<dyn Page>> {
        let GeneratorRef::Named { section, name } = generator_ref else {
            return None;
        };
        let editor = ChordsEditor {
            section,
            name,
            edited_row: 0,
        };
        Some(Box::new(OneRowEditor::new(editor)))
    }
}
