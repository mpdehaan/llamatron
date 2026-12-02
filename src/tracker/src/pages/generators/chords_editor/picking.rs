// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Choosing in a Chords generator's progression: a chord from the Chord dialog, and a ready-made progression that
//! fills it.

use llamatron_model::schema::tables::limits::MAX_PROGRESSION_INVERSION;
use llamatron_names::file_format::PROGRESSION_CHORDS;
use llamatron_names::units::HALF_STEPS_PER_OCTAVE;
use llamatron_names::{file_format, fill};
use llamatron_strings::{labels, marks, messages, named};

use super::{ChordsEditor, Rows, MAJOR_SHAPE, SCALE_ROW, SHARP_WRITTEN, TENSION_ROW};
use crate::music::chord_text::shape_of;
use crate::page_core::app::App;
use crate::pages::generators::generator_editor::ROMAN_NUMERALS;
use crate::widgets::panels::grid_picker::{GridChoices, GridPage};

/// How many half steps a numeral of a named progression, such as bVII, is above the key's root.
fn numeral_half_steps(numeral: &str) -> i64 {
    let (shift, bare) = if let Some(rest) = numeral.strip_prefix(file_format::Accidental::FLAT) {
        (-1, rest)
    } else if let Some(rest) = numeral.strip_prefix(SHARP_WRITTEN) {
        (1, rest)
    } else {
        (0, numeral)
    };
    let place = ROMAN_NUMERALS
        .iter()
        .position(|each| *each == bare.to_uppercase())
        .unwrap_or(0);
    MAJOR_SHAPE[place] + shift
}

/// A named progression's chords as (degrees, sharps and flats) in a scale of a shape.
fn matched_to(shape: &[i64], written: &str) -> (Vec<i64>, Vec<Option<String>>) {
    let (mut degrees, mut accidentals) = (Vec::new(), Vec::new());
    for numeral in written.split_whitespace() {
        let within = numeral_half_steps(numeral).rem_euclid(HALF_STEPS_PER_OCTAVE);
        if let Some(place) = shape.iter().position(|step| *step == within) {
            degrees.push(place as i64 + 1);
            accidentals.push(None);
        } else if let Some(place) = shape.iter().position(|step| *step == within + 1) {
            degrees.push(place as i64 + 1);
            accidentals.push(Some(file_format::Accidental::FLAT.to_string()));
        } else {
            let below = shape.iter().rposition(|step| *step < within).unwrap_or(0);
            degrees.push(below as i64 + 1);
            accidentals.push(Some(SHARP_WRITTEN.to_string()));
        }
    }
    (degrees, accidentals)
}

/// A named progression's numerals as the picker shows them, with flat signs.
fn shown_numerals(written: &str) -> String {
    let flat = marks::MSG_ACCIDENTAL_MARKS
        .iter()
        .find(|(each, _)| *each == file_format::Accidental::FLAT)
        .map_or(file_format::Accidental::FLAT, |(_, mark)| mark);
    let shown: Vec<String> = written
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
    /// Open the Chord dialog on a chord, on the list of the row the cursor is on, and store what it answers: its quality,
    /// tensions, scale and inversion; with no quality the chord is the scale's own triad.
    pub(super) fn pick_chord(&self, app: &mut App, place: usize) {
        use crate::dialogs::chord::{
            ChordChoice, ChordDialog, ChordDialogOptions, QUALITY_LIST, SCALE_LIST, TENSION_LIST,
        };
        let rows = self.rows(app);
        let current = ChordChoice {
            quality: rows.qualities[place].clone(),
            inversion: rows.inversions[place],
            tensions: (!rows.tensions[place].is_empty()).then(|| rows.tensions[place].clone()),
            kind: rows.scales[place].clone(),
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
            let said = labels::MSG_CHORD_NAMES
                .iter()
                .find(|(each, _)| each == symbol)
                .map_or("", |(_, said)| *said);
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
                (fill::CHORD, (place + 1).into()),
                (fill::PROGRESSION, self.name.as_str().into()),
            ],
        );
        let said_editor = ChordsEditor {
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
            opens_on,
            said: Box::new(move |app: &App, choice: &ChordChoice| {
                let mut rows = said_editor.rows(app);
                rows.qualities[place] = choice.quality.clone();
                rows.tensions[place] = choice.tensions.clone().unwrap_or_default();
                rows.scales[place] = choice.kind.clone();
                Self::in_words(app, &rows, place).sentences()
            }),
            keyboard: None,
            moved: None,
            then: Box::new(move |app: &mut App, choice: &ChordChoice| {
                let mut rows = editor.rows(app);
                rows.qualities[place] = choice.quality.clone();
                rows.tensions[place] = choice.tensions.clone().unwrap_or_default();
                rows.scales[place] = choice.kind.clone();
                rows.inversions[place] = choice.inversion;
                editor.store(app, rows);
            }),
        };
        app.show_dialog(Box::new(ChordDialog::new(options)));
    }

    /// Fill the chords with a progression as written, matched to the song's scale, every other row left blank, and
    /// put the cursor on the first chord.
    fn fill_with(&self, app: &mut App, written: &str) {
        let shape = shape_of(Self::scale(app).as_ref());
        let (chords, accidentals) = matched_to(&shape, written);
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

    /// Fill the chords with a named progression from a picker of two columns, matched to the song's scale: a chord whose
    /// root is a note of the scale becomes that plain degree, any other the degree a half step above it with a flat, or,
    /// past the scale's last note, the one below it with a sharp; every other row of the chords is left blank.
    pub(super) fn pick_progression(&self, app: &mut App) {
        use crate::dialogs::{grouped_grid, GridChoiceDialog, WhenChosen};
        use crate::tables::choices::progressions::NAMED_PROGRESSIONS;
        let keys: Vec<(&str, &str)> = NAMED_PROGRESSIONS
            .iter()
            .flat_map(|column| column.iter().copied())
            .collect();
        let mut columns = Vec::new();
        let mut place = 0;
        for (heading, column) in labels::MSG_PROGRESSION_GROUPS
            .iter()
            .zip(NAMED_PROGRESSIONS)
        {
            columns.push(vec![(
                heading.to_string(),
                (place..place + column.len()).collect(),
            )]);
            place += column.len();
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
            .map(|(_, written)| shown_numerals(written))
            .collect();
        let pages = vec![GridPage::unnamed(grouped_grid(&columns))];
        let first = 0;
        let grid = GridChoices::new(options, pages, first);
        let editor = ChordsEditor {
            section: self.section,
            name: self.name.clone(),
            edited_row: self.edited_row,
        };
        let written: Vec<&'static str> = keys.iter().map(|(_, written)| *written).collect();
        let fill = move |app: &mut App, written: &&'static str| editor.fill_with(app, written);
        let dialog = GridChoiceDialog::new(
            messages::MSG_PROGRESSION_PICKER_TITLE,
            grid,
            Some(details),
            WhenChosen::running(written, fill),
        );
        app.show_dialog(Box::new(dialog));
    }
}
