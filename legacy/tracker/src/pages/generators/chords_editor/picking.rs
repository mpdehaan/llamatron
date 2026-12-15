// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Picks a chord for a progression, and fills a progression from a named one.

use llamatron_model::file::constants::file_format;
use llamatron_model::file::constants::file_format::PROGRESSION_CHORDS;
use llamatron_model::objects::choices::accidental_sign::AccidentalSign;
use llamatron_model::objects::choices::written_chord::chord_said;
use llamatron_model::objects::generators::chords::MAX_PROGRESSION_INVERSION;
use llamatron_music_theory::constants::units::HALF_STEPS_PER_OCTAVE;
use llamatron_music_theory::numeral::ROMAN_NUMERALS;
use llamatron_session::music::chord_text::scale_shape;
use llamatron_strings::messages;

use super::{ChordsEditor, ProgressionRows, MAJOR_SHAPE, SCALE_ROW, SHARP, TENSION_ROW};
use crate::prelude::*;
use crate::widgets::panels::grid_picker::{GridPickerChoices, GridPickerPage};

fn numeral_half_steps(numeral: &str) -> i64 {
    let (shift, bare_numeral) =
        if let Some(rest) = numeral.strip_prefix(file_format::Accidental::FLAT) {
            (-1, rest)
        } else if let Some(rest) = numeral.strip_prefix(SHARP) {
            (1, rest)
        } else {
            (0, numeral)
        };
    let index =
        ROMAN_NUMERALS.iter().position(|each| *each == bare_numeral.to_uppercase()).unwrap_or(0);
    MAJOR_SHAPE[index] + shift
}

/// Returns degrees and accidentals. A root that is not in the scale is the flat of the note a half step above it, or
/// else the sharp of the nearest note below it.
fn match_to_scale(shape: &[i64], numerals: &str) -> (Vec<i64>, Vec<Option<String>>) {
    let (mut degrees, mut accidentals) = (Vec::new(), Vec::new());
    for numeral in numerals.split_whitespace() {
        let within = numeral_half_steps(numeral).rem_euclid(HALF_STEPS_PER_OCTAVE);
        if let Some(index) = shape.iter().position(|step| *step == within) {
            degrees.push(index as i64 + 1);
            accidentals.push(None);
        } else if let Some(index) = shape.iter().position(|step| *step == within + 1) {
            degrees.push(index as i64 + 1);
            accidentals.push(Some(file_format::Accidental::FLAT.to_string()));
        } else {
            let below = shape.iter().rposition(|step| *step < within).unwrap_or(0);
            degrees.push(below as i64 + 1);
            accidentals.push(Some(SHARP.to_string()));
        }
    }
    (degrees, accidentals)
}

fn shown_numerals(numerals: &str) -> String {
    let flat = AccidentalSign::Flat.shown_name();
    let shown: Vec<String> = numerals
        .split_whitespace()
        .map(|numeral| match numeral.strip_prefix(file_format::Accidental::FLAT) {
            Some(rest) => format!("{flat}{rest}"),
            None => numeral.to_string(),
        })
        .collect();
    shown.join(marks::MSG_PRESET_NUMERALS_SEPARATOR)
}

impl ChordsEditor {
    pub(super) fn pick_chord(&self, app: &mut App, index: usize) {
        use llamatron_session::chord_dialog::{ChordChoice, ChordList, ChordOffer, ChordPicker};

        use crate::dialogs::chord::{ChordDialog, ChordDialogOptions};
        let rows = self.rows(app);
        let current = ChordChoice {
            quality: rows.qualities[index].clone(),
            inversion: rows.inversions[index],
            tensions: (!rows.tensions[index].is_empty()).then(|| rows.tensions[index].clone()),
            kind: rows.scales[index].clone(),
            doubling: None,
        };
        let mut qualities = vec![None];
        qualities.extend(PROGRESSION_CHORDS.iter().map(|symbol| Some(symbol.to_string())));
        let mut quality_names = vec![messages::MSG_QUALITY_FROM_SCALE.to_string()];
        quality_names.extend(PROGRESSION_CHORDS.iter().map(|symbol| {
            let said = chord_said(symbol);
            named(
                marks::MSG_CHORD_SYMBOL_NAMED,
                &[(fill::SYMBOL, (*symbol).into()), (fill::NAME, said.into())],
            )
        }));
        let mut inversions = vec![None];
        inversions.extend((1..=MAX_PROGRESSION_INVERSION).map(Some));
        let opens_on = match self.edited_row {
            TENSION_ROW => ChordList::Tension,
            SCALE_ROW => ChordList::Scale,
            _ => ChordList::Quality,
        };
        let where_ = named(
            messages::MSG_CHORD_OF_PROGRESSION,
            &[(fill::CHORD, (index + 1).into()), (fill::PROGRESSION, self.name.as_str().into())],
        );
        let describing_editor = ChordsEditor {
            section: self.section,
            name: self.name.clone(),
            edited_row: self.edited_row,
        };
        let editor = ChordsEditor {
            section: self.section,
            name: self.name.clone(),
            edited_row: self.edited_row,
        };
        let offer = ChordOffer {
            title: named(
                messages::MSG_CHORD_DIALOG_TITLE,
                &[(fill::WHERE, where_.as_str().into())],
            ),
            qualities,
            quality_names,
            inversions,
            doublings: None,
        };
        let options = ChordDialogOptions {
            picker: ChordPicker::new(offer, current, opens_on),
            describe: Box::new(move |app: &App, choice: &ChordChoice| {
                let mut rows = describing_editor.rows(app);
                rows.qualities[index] = choice.quality.clone();
                rows.tensions[index] = choice.tensions.clone().unwrap_or_default();
                rows.scales[index] = choice.kind.clone();
                Self::in_words(app, &rows, index).sentences()
            }),
            keyboard: None,
            on_change: None,
            on_choose: Box::new(move |app: &mut App, choice: &ChordChoice| {
                let mut rows = editor.rows(app);
                rows.qualities[index] = choice.quality.clone();
                rows.tensions[index] = choice.tensions.clone().unwrap_or_default();
                rows.scales[index] = choice.kind.clone();
                rows.inversions[index] = choice.inversion;
                editor.store(app, rows);
            }),
        };
        app.show_dialog(Box::new(ChordDialog::new(options)));
    }

    fn fill_with(&self, app: &mut App, numerals: &str) {
        let shape = scale_shape(Self::scale(app).as_ref());
        let (chords, accidentals) = match_to_scale(&shape, numerals);
        let count = chords.len();
        let rows = ProgressionRows {
            chords,
            accidentals,
            qualities: vec![None; count],
            tensions: vec![Vec::new(); count],
            scales: vec![None; count],
            inversions: vec![None; count],
        };
        self.store(app, rows);
        app.cursor_to("0");
    }

    pub(super) fn pick_progression(&self, app: &mut App) {
        use crate::dialogs::{grouped_grid, GridPickerDialog, OnChoice};
        use crate::tables::choices::progressions::{NamedProgression, NAMED_PROGRESSIONS};
        let keys: Vec<NamedProgression> =
            NAMED_PROGRESSIONS.iter().flat_map(|column| column.iter().copied()).collect();
        let mut columns = Vec::new();
        let mut index = 0;
        for (heading, column) in labels::MSG_PROGRESSION_GROUPS.iter().zip(NAMED_PROGRESSIONS) {
            columns
                .push(vec![(Some(heading.to_string()), (index..index + column.len()).collect())]);
            index += column.len();
        }
        let options = keys.iter().map(|progression| progression.shown.to_string()).collect();
        let details = keys.iter().map(|progression| shown_numerals(progression.numerals)).collect();
        let pages = vec![GridPickerPage::unnamed(grouped_grid(&columns))];
        let first = 0;
        let grid = GridPickerChoices::new(options, pages, first);
        let editor = ChordsEditor {
            section: self.section,
            name: self.name.clone(),
            edited_row: self.edited_row,
        };
        let numerals: Vec<&'static str> =
            keys.iter().map(|progression| progression.numerals).collect();
        let fill = move |app: &mut App, numerals: &&'static str| editor.fill_with(app, numerals);
        let dialog = GridPickerDialog::new(
            messages::MSG_PROGRESSION_PICKER_TITLE,
            grid,
            Some(details),
            OnChoice::running(numerals, fill),
        );
        app.show_dialog(Box::new(dialog));
    }
}
