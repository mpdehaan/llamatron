// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Picks a chord for a progression, and fills a progression from a named one.

use llamatron_model::schema::tables::limits::MAX_PROGRESSION_INVERSION;
use llamatron_names::file_format::PROGRESSION_CHORDS;
use llamatron_names::pairs::lookup;
use llamatron_names::units::HALF_STEPS_PER_OCTAVE;
use llamatron_names::{file_format, fill};
use llamatron_strings::{labels, marks, messages, named};

use super::{ChordsEditor, Rows, MAJOR_SHAPE, SCALE_ROW, SHARP, TENSION_ROW};
use crate::music::chord_text::scale_shape;
use crate::page_core::app::App;
use crate::pages::generators::generator_editor::ROMAN_NUMERALS;
use crate::widgets::panels::grid_picker::{GridChoices, GridPage};

fn numeral_half_steps(numeral: &str) -> i64 {
    let (shift, bare_numeral) =
        if let Some(rest) = numeral.strip_prefix(file_format::Accidental::FLAT) {
            (-1, rest)
        } else if let Some(rest) = numeral.strip_prefix(SHARP) {
            (1, rest)
        } else {
            (0, numeral)
        };
    let index = ROMAN_NUMERALS
        .iter()
        .position(|each| *each == bare_numeral.to_uppercase())
        .unwrap_or(0);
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
    let flat = lookup(marks::MSG_ACCIDENTAL_MARKS, &file_format::Accidental::FLAT)
        .copied()
        .unwrap_or(file_format::Accidental::FLAT);
    let shown: Vec<String> = numerals
        .split_whitespace()
        .map(
            |numeral| match numeral.strip_prefix(file_format::Accidental::FLAT) {
                Some(rest) => format!("{flat}{rest}"),
                None => numeral.to_string(),
            },
        )
        .collect();
    shown.join(marks::MSG_PRESET_NUMERALS_SEPARATOR)
}

impl ChordsEditor {
    pub(super) fn pick_chord(&self, app: &mut App, index: usize) {
        use crate::dialogs::chord::{
            ChordChoice, ChordDialog, ChordDialogOptions, QUALITY_LIST, SCALE_LIST, TENSION_LIST,
        };
        let rows = self.rows(app);
        let current = ChordChoice {
            quality: rows.qualities[index].clone(),
            inversion: rows.inversions[index],
            tensions: (!rows.tensions[index].is_empty()).then(|| rows.tensions[index].clone()),
            kind: rows.scales[index].clone(),
            doubling: None,
        };
        let mut qualities = vec![None];
        qualities.extend(
            PROGRESSION_CHORDS
                .iter()
                .map(|symbol| Some(symbol.to_string())),
        );
        let mut quality_names = vec![messages::MSG_QUALITY_FROM_SCALE.to_string()];
        quality_names.extend(PROGRESSION_CHORDS.iter().map(|symbol| {
            let said = lookup(labels::MSG_CHORD_NAMES, symbol)
                .copied()
                .unwrap_or("");
            named(
                marks::MSG_CHORD_SYMBOL_NAMED,
                &[(fill::SYMBOL, (*symbol).into()), (fill::NAME, said.into())],
            )
        }));
        let mut inversions = vec![None];
        inversions.extend((1..=MAX_PROGRESSION_INVERSION).map(Some));
        let opens_on = match self.edited_row {
            TENSION_ROW => TENSION_LIST,
            SCALE_ROW => SCALE_LIST,
            _ => QUALITY_LIST,
        };
        let where_ = named(
            messages::MSG_CHORD_OF_PROGRESSION,
            &[
                (fill::CHORD, (index + 1).into()),
                (fill::PROGRESSION, self.name.as_str().into()),
            ],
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
        let options = ChordDialogOptions {
            title: named(
                messages::MSG_CHORD_DIALOG_TITLE,
                &[(fill::WHERE, where_.as_str().into())],
            ),
            qualities,
            quality_names,
            inversions,
            doublings: None,
            current,
            initial_list: opens_on,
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
        let rows = Rows {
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
        use crate::dialogs::{grouped_grid, GridChoiceDialog, WhenChosen};
        use crate::tables::choices::progressions::NAMED_PROGRESSIONS;
        let keys: Vec<(&str, &str)> = NAMED_PROGRESSIONS
            .iter()
            .flat_map(|column| column.iter().copied())
            .collect();
        let mut columns = Vec::new();
        let mut index = 0;
        for (heading, column) in labels::MSG_PROGRESSION_GROUPS
            .iter()
            .zip(NAMED_PROGRESSIONS)
        {
            columns.push(vec![(
                heading.to_string(),
                (index..index + column.len()).collect(),
            )]);
            index += column.len();
        }
        let options = keys
            .iter()
            .map(|(key, _)| {
                labels::MSG_PROGRESSION_NAMES
                    .iter()
                    .find(|(each, _)| each == key)
                    .map_or(key.to_string(), |(_, shown)| shown.to_string())
            })
            .collect();
        let details = keys
            .iter()
            .map(|(_, numerals)| shown_numerals(numerals))
            .collect();
        let pages = vec![GridPage::unnamed(grouped_grid(&columns))];
        let first = 0;
        let grid = GridChoices::new(options, pages, first);
        let editor = ChordsEditor {
            section: self.section,
            name: self.name.clone(),
            edited_row: self.edited_row,
        };
        let numerals: Vec<&'static str> = keys.iter().map(|(_, numerals)| *numerals).collect();
        let fill = move |app: &mut App, numerals: &&'static str| editor.fill_with(app, numerals);
        let dialog = GridChoiceDialog::new(
            messages::MSG_PROGRESSION_PICKER_TITLE,
            grid,
            Some(details),
            WhenChosen::running(numerals, fill),
        );
        app.show_dialog(Box::new(dialog));
    }
}
