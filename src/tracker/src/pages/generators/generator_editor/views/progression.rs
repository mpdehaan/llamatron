// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A chord progression, shown as Roman numerals in the song's scale, edited in its own editor.

use llamatron_engine::units::{
    AUGMENTED_FIFTH, DIMINISHED_FIFTH, MAJOR_THIRD, MINOR_THIRD, PERFECT_FIFTH,
};
use llamatron_model::file::data::Data;
use llamatron_names::file_format::Quality;
use llamatron_names::generator_names;
use llamatron_names::units::HALF_STEPS_PER_OCTAVE;
use llamatron_strings::{legends, marks};

use crate::document::settings::named_in;
use crate::fields::field::Field;
use crate::music::patterns::scale_half_steps;
use crate::page_core::app::App;
use crate::page_core::page::Page;
use crate::pages::generators::chords_editor::ChordsEditor;
use crate::pages::generators::generator_editor::views::View;
use crate::pages::generators::generator_editor::GeneratorFieldBuilder;
use crate::pages::generators::generator_home::GeneratorHome;
use crate::pages::one_row_editor::OneRowEditor;
use crate::tables::generator_views::ProgressionView;

/// The major scale's half steps, which a song with no scale places degrees by.
const MAJOR_SHAPE: [i64; 7] = [0, 2, 4, 5, 7, 9, 11];
pub(crate) const ROMAN_NUMERALS: [&str; 7] = ["I", "II", "III", "IV", "V", "VI", "VII"];
/// A scale's third and fifth, two and four steps above a degree.
const THIRD_STEPS: i64 = 2;
const FIFTH_STEPS: i64 = 4;

/// How far above a degree of a scale the degree some steps up the scale is, in half steps within an octave.
fn half_steps_above(shape: &[i64], place: i64, steps: i64) -> i64 {
    let length = shape.len() as i64;
    let above = shape[((place + steps) % length) as usize];
    (above - shape[place as usize]).rem_euclid(HALF_STEPS_PER_OCTAVE)
}

/// The quality of the triad with a third and a fifth so many half steps above its root.
fn triad_quality(third: i64, fifth: i64) -> &'static str {
    if third == MINOR_THIRD && fifth == PERFECT_FIFTH {
        return Quality::MINOR;
    }
    if third == MINOR_THIRD && fifth == DIMINISHED_FIFTH {
        return Quality::DIMINISHED;
    }
    if third == MAJOR_THIRD && fifth == AUGMENTED_FIFTH {
        return Quality::AUGMENTED;
    }
    Quality::MAJOR
}

/// The sharp or the flat in front of a chord with an accidental, nothing for one with none.
fn accidental_mark(accidental: Option<&str>) -> &'static str {
    let Some(accidental) = accidental else {
        return "";
    };
    let mut marked = marks::MSG_ACCIDENTAL_MARKS.iter();
    let found = marked.find(|(named, _)| *named == accidental);
    found.map_or("", |(_, mark)| mark)
}

/// A chord's Roman numeral in a scale: upper case major, lower case minor, a mark for diminished or augmented, a
/// sharp or a flat in front, the quality the triad the scale builds on the degree has, or the first degree's where it
/// has an accidental.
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

/// The half steps of the scale a progression's degrees are placed in: the song's scale, or the major scale where the
/// song has none.
fn degrees_shape(app: &App) -> Vec<i64> {
    let Some(scale) = app.document.song().get_scale_name() else {
        return MAJOR_SHAPE.to_vec();
    };
    let shape = scale_half_steps(app.document.get_setlist(), &scale);
    if shape.is_empty() {
        return MAJOR_SHAPE.to_vec();
    }
    shape
}

/// The degrees a progression writes, the first degree alone where it writes none.
fn written_degrees(chords: Option<&[Data]>) -> Vec<i64> {
    let first_degree = 1;
    let Some(chords) = chords else {
        return vec![first_degree];
    };
    let mut degrees = Vec::new();
    for degree in chords.iter().filter_map(Data::as_whole) {
        degrees.push(degree as i64);
    }
    degrees
}

impl View for ProgressionView {
    fn fields(&'static self, made: &mut GeneratorFieldBuilder<'_>) -> Vec<Field> {
        let shape = degrees_shape(made.app);
        let chords = made
            .stored_value(generator_names::CHORDS)
            .and_then(Data::as_list);
        let written = made
            .stored_value(generator_names::ACCIDENTALS)
            .and_then(Data::as_list);
        let accidentals = written.unwrap_or(&[]);
        let mut numerals = Vec::new();
        for (place, degree) in written_degrees(chords).into_iter().enumerate() {
            let accidental = accidentals.get(place).and_then(Data::as_str);
            numerals.push(roman_numeral(&shape, degree, accidental));
        }
        let shown = numerals.join(marks::MSG_NUMERALS_SEPARATOR);
        vec![Field::custom(self.label, &shown).with_enter(legends::What::EDIT)]
    }

    /// The progression's editor. A progression is a named generator's alone: no track or clip builds one in.
    fn editor(
        &self,
        _app: &mut App,
        _kind: &'static str,
        home: GeneratorHome,
    ) -> Option<Box<dyn Page>> {
        let GeneratorHome::Named { section, name } = home else {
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
