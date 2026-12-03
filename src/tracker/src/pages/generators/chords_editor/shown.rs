// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Writes a progression's chords as text: names, Roman numerals, accidentals, tensions and scales.

use llamatron_engine::units::{AUGMENTED_FIFTH, DIMINISHED_FIFTH, MINOR_THIRD};
use llamatron_names::fill;
use llamatron_strings::spoken::as_words;
use llamatron_strings::{marks, named};

use super::{ChordsEditor, Rows, FIGURE_DEGREE, MAX_CELL_TEXT};
use crate::music::chord_text::{
    borrowed, chord_half_steps, in_title_case, ChordInWords, ChordScale,
};
use crate::music::patterns::scale_root;
use crate::page_core::app::App;
use crate::pages::generators::generator_editor::ROMAN_NUMERALS;
use crate::screen::text::cell_width;

pub(super) fn tensions_text(tensions: &[String]) -> String {
    if tensions.is_empty() {
        return String::new();
    }
    for separator in [marks::MSG_TENSIONS_IN_CELL_SEPARATOR, ""] {
        let joined = tensions.join(separator);
        if cell_width(&joined) <= MAX_CELL_TEXT {
            return joined;
        }
    }
    named(
        marks::MSG_TENSIONS_COUNTED,
        &[(fill::COUNT, tensions.len().into())],
    )
}

pub(super) fn accidental_mark(accidental: Option<&str>) -> &'static str {
    accidental
        .and_then(|accidental| {
            marks::MSG_ACCIDENTAL_MARKS
                .iter()
                .find(|(found, _)| *found == accidental)
        })
        .map_or("", |(_, mark)| mark)
}

fn scale_kind(app: &App, name: &str) -> Option<String> {
    match app.document.setlist().named_scale(name) {
        Some(scale) => scale.kind().as_str().map(str::to_string),
        _ => None,
    }
}

pub(super) fn scale_text(kind: Option<&str>) -> String {
    kind.map_or(String::new(), |kind| {
        in_title_case(&as_words(kind))
            .chars()
            .take(MAX_CELL_TEXT)
            .collect()
    })
}

impl ChordsEditor {
    pub(super) fn scale(app: &App) -> Option<ChordScale> {
        let song = app.document.song();
        let name = song.scale_name()?;
        let setlist = app.document.setlist();
        ChordScale::new(
            &scale_root(setlist, &name),
            scale_kind(app, &name)?.as_str(),
        )
    }

    pub(super) fn in_words(app: &App, rows: &Rows, index: usize) -> ChordInWords {
        let accidental = rows.accidentals[index].clone();
        let quality = rows.qualities[index].clone();
        let own_degree = if accidental.is_some() && quality.is_none() {
            Some(FIGURE_DEGREE)
        } else {
            None
        };
        ChordInWords {
            scale: Self::scale(app),
            degree: rows.chords[index],
            accidental,
            kind: rows.scales[index].clone(),
            symbol: quality,
            tensions: rows.tensions[index].clone(),
            own_degree,
            single_note: false,
            doubling: None,
        }
    }

    pub(super) fn numeral(app: &App, rows: &Rows, index: usize) -> String {
        let degree = rows.chords[index];
        let accidental = rows.accidentals[index].as_deref();
        let quality = rows.qualities[index].as_deref();
        let own_degree = if accidental.is_some() && quality.is_none() {
            Some(FIGURE_DEGREE)
        } else {
            None
        };
        let scale = Self::scale(app);
        let drawn_from = borrowed(scale.as_ref(), rows.scales[index].as_deref());
        let own = chord_half_steps(drawn_from.as_ref(), degree, quality, &[], own_degree);
        let mut numeral = ROMAN_NUMERALS
            [(degree - 1).rem_euclid(ROMAN_NUMERALS.len() as i64) as usize]
            .to_string();
        if own.first() == Some(&MINOR_THIRD) {
            numeral = numeral.to_lowercase();
        }
        let mark = match own.get(1) {
            Some(&DIMINISHED_FIFTH) => marks::MSG_DIMINISHED_NUMERAL_MARK,
            Some(&AUGMENTED_FIFTH) => marks::MSG_AUGMENTED_NUMERAL_MARK,
            _ => "",
        };
        format!("{}{numeral}{mark}", accidental_mark(accidental))
    }
}
