// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Writes a progression's chords as text: names, Roman numerals, accidentals, tensions and scales.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_engine::units::{AUGMENTED_FIFTH, DIMINISHED_FIFTH, MINOR_THIRD};
use llamatron_model::objects::choices::accidental_sign::accidental_mark;
use llamatron_model::objects::song;
use llamatron_music_theory::numeral::ROMAN_NUMERALS;
use llamatron_session::drawing::text::cell_width;
use llamatron_session::music::chord_text::{
    borrowed, in_title_case, own_half_steps, ChordInWords, ChordScale,
};
use llamatron_session::music::scene_notes::chord_scale;
use llamatron_strings::spoken::as_words;

use super::{ChordsEditor, ProgressionRows, FIGURE_DEGREE, MAX_CELL_TEXT};
use crate::prelude::*;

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
    named(marks::MSG_TENSIONS_COUNTED, &[(fill::COUNT, tensions.len().into())])
}

pub(super) fn scale_text(kind: Option<&str>) -> String {
    kind.map_or(String::new(), |kind| {
        in_title_case(&as_words(kind)).chars().take(MAX_CELL_TEXT).collect()
    })
}

impl ChordsEditor {
    pub(super) fn scale(app: &App) -> Option<ChordScale> {
        chord_scale(app.session.document.setlist(), &app.session.document.song().own(&song::SCALE)?)
    }

    pub(super) fn in_words(app: &App, rows: &ProgressionRows, index: usize) -> ChordInWords {
        let accidental = rows.accidentals[index].clone();
        let quality = rows.qualities[index].clone();
        let own_degree =
            if accidental.is_some() && quality.is_none() { Some(FIGURE_DEGREE) } else { None };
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

    pub(super) fn numeral(app: &App, rows: &ProgressionRows, index: usize) -> String {
        let degree = rows.chords[index];
        let accidental = rows.accidentals[index].as_deref();
        let quality = rows.qualities[index].as_deref();
        let own_degree =
            if accidental.is_some() && quality.is_none() { Some(FIGURE_DEGREE) } else { None };
        let scale = Self::scale(app);
        let drawn_from = borrowed(scale.as_ref(), rows.scales[index].as_deref());
        let own = own_half_steps(drawn_from.as_ref(), degree, quality, own_degree);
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
