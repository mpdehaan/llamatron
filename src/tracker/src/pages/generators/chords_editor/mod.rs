// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The page that edits the progression of a Chords generator.

mod keys;
mod picking;
mod shown;

use llamatron_model::objects::choices::accidental_sign::accidental_mark;
use llamatron_model::objects::generators::chords::ChordsSettings;
use llamatron_model::objects::generators::GeneratorSettings;
use llamatron_model::schema::tables::limits::{
    MAX_PROGRESSION_CHORDS, MAX_PROGRESSION_DEGREE, MIN_PROGRESSION_CHORDS, MIN_PROGRESSION_DEGREE,
};
use llamatron_names::file_format::TENSIONS;
use llamatron_names::{file_format, fill, generator_names};
use llamatron_strings::{labels, messages, named};

use self::keys::KEY_ENTRIES;
use self::shown::{scale_text, tensions_text};
use crate::document::history::Renames;
use crate::keybindings::{Binding, ChordsEditor as Keys, KeyClass};
use crate::keys::stepping::{arrow_step, stepped_place};
use crate::page_core::app::App;
use crate::page_core::page::{
    editing_caption, follow_name, item_crumb, named_exists, Identity, Named,
};
use crate::pages::generators::generator_editor::caption_word;
use crate::pages::generators::generator_ref::GeneratorRef;
use crate::pages::one_row_editor::{OneRow, RowWindow, StepKeyEntry};
use crate::screen::themes::{self, Color};
use crate::widgets::controls::vertical_gauge::{gauge_cell, Resolution};
use crate::widgets::grids::row_grid::{GridLine, HeadingStyle};
use crate::widgets::panels::frame::Edge;

const CELL_WIDTH: usize = 7;
const CHORD_ROW: usize = 0;
const ACCIDENTAL_ROW: usize = 1;
const QUALITY_ROW: usize = 2;
const TENSION_ROW: usize = 3;
const SCALE_ROW: usize = 4;
const INVERSION_ROW: usize = 5;
const EDITED_ROWS: usize = 6;

const STOPPING_ROWS: [usize; 3] = [QUALITY_ROW, TENSION_ROW, SCALE_ROW];
const GAUGE_LINES: i64 = (MAX_PROGRESSION_DEGREE + 1) / 2;
const FIGURE_DEGREE: i64 = 1;
const MAX_CELL_TEXT: usize = 5;

const ACCIDENTAL_CYCLE: [&str; 2] = [
    file_format::Accidental::SHARP,
    file_format::Accidental::FLAT,
];

pub struct ChordsEditor {
    pub section: &'static str,
    pub name: String,
    pub edited_row: usize,
}

#[derive(Default)]
struct Rows {
    chords: Vec<i64>,
    accidentals: Vec<Option<String>>,
    qualities: Vec<Option<String>>,
    tensions: Vec<Vec<String>>,
    scales: Vec<Option<String>>,
    inversions: Vec<Option<i64>>,
}

/// A progression's row as stored: None where no chord names anything.
fn row_of<T>(values: Vec<Option<T>>) -> Option<Vec<Option<T>>> {
    values.iter().any(Option::is_some).then_some(values)
}

/// A chord's tensions in the order the tensions are listed, each only once.
fn ordered_tensions(held: Option<Vec<String>>) -> Vec<String> {
    let held = held.unwrap_or_default();
    TENSIONS
        .iter()
        .map(|(tension, _)| tension.to_string())
        .filter(|tension| held.contains(tension))
        .collect()
}

impl ChordsEditor {
    fn generator_ref(&self) -> GeneratorRef {
        GeneratorRef::Named {
            section: self.section,
            name: self.name.clone(),
        }
    }

    fn rows(&self, app: &App) -> Rows {
        let held = self.generator_ref().settings(&app.document);
        let settings = held.or_else(|| GeneratorSettings::of_kind(generator_names::CHORDS));
        let Some(settings) = settings else {
            return Rows::default();
        };
        let chords = settings
            .own_progression_chords()
            .unwrap_or_else(|| settings.progression_chords());
        let count = chords.len();
        Rows {
            accidentals: settings.accidentals(count),
            qualities: settings.qualities(count),
            scales: settings.scale_names(count),
            inversions: settings.inversions(count),
            tensions: settings
                .tensions(count)
                .into_iter()
                .map(ordered_tensions)
                .collect(),
            chords,
        }
    }

    fn store(&self, app: &mut App, rows: Rows) {
        let tensions: Vec<Option<Vec<String>>> = rows
            .tensions
            .into_iter()
            .map(|held| (!held.is_empty()).then_some(held))
            .collect();
        self.generator_ref().change(app, |settings| {
            settings.set_progression_chords(Some(rows.chords))?;
            settings.set_accidentals(row_of(rows.accidentals))?;
            settings.set_inversions(row_of(rows.inversions))?;
            settings.set_scale_names(row_of(rows.scales))?;
            settings.set_qualities(row_of(rows.qualities))?;
            settings.set_tensions(row_of(tensions))
        });
    }
}

impl Named for ChordsEditor {
    fn name(&self) -> &'static str {
        "ChordsEditor"
    }

    fn class(&self) -> &'static KeyClass {
        &Keys::CLASS
    }
}

impl Identity for ChordsEditor {
    fn follow_renames(&mut self, renames: &Renames) {
        let section = self.section;
        follow_name(&mut self.name, section, renames);
    }

    fn still_exists(&self, app: &App) -> bool {
        named_exists(app, self.section, &self.name)
    }

    fn crumbs(&self, _app: &App) -> Vec<String> {
        vec![
            labels::Crumb::GENERATORS.to_string(),
            item_crumb(self.name.as_str()),
            labels::Crumb::CHORDS.to_string(),
        ]
    }

    fn caption(&self, _app: &App) -> Option<String> {
        let what = caption_word(generator_names::CHORDS).to_uppercase();
        Some(editing_caption(&what, self.name.as_str()))
    }

    fn theme(&self) -> Option<Color> {
        Some(themes::GENERATORS)
    }
}

impl OneRow for ChordsEditor {
    fn cell_width(&self) -> usize {
        CELL_WIDTH
    }

    fn max_value(&self) -> i64 {
        MAX_PROGRESSION_DEGREE
    }

    fn max_steps(&self) -> usize {
        MAX_PROGRESSION_CHORDS as usize
    }

    fn min_steps(&self) -> usize {
        MIN_PROGRESSION_CHORDS as usize
    }

    fn insert(&self) -> &'static Binding {
        &Keys::INSERT_STEP
    }

    fn remove(&self) -> &'static Binding {
        &Keys::REMOVE_STEP
    }

    fn edits_numbers(&self) -> bool {
        false
    }

    fn move_binding(&self) -> &'static Binding {
        &Keys::MOVE
    }

    fn values(&self, app: &App) -> Vec<Option<i64>> {
        self.rows(app).chords.into_iter().map(Some).collect()
    }

    fn status_text(&self, app: &App, step: usize) -> String {
        let rows = self.rows(app);
        let index = named(
            messages::MSG_RESTING_CHORD,
            &[(fill::CHORD, (step + 1).into())],
        );
        Self::in_words(app, &rows, step).status_text(&index)
    }

    fn lines(
        &self,
        app: &App,
        heading: &dyn Fn(String, HeadingStyle) -> GridLine,
        window: RowWindow,
    ) -> Vec<GridLine> {
        let RowWindow {
            first, last, step, ..
        } = window;
        let rows = self.rows(app);
        let count = last - first;
        let selected = |row: usize| (self.edited_row == row).then_some(step);
        let row =
            |label: &str, cells: Vec<(usize, String)>, selected: Option<usize>| GridLine::Row {
                label: label.to_string(),
                cells,
                selected,
                bold: false,
            };
        let cells = |text: &dyn Fn(usize) -> String| -> Vec<(usize, String)> {
            (first..last).map(|index| (index, text(index))).collect()
        };
        let mut lines = vec![
            heading(messages::MSG_CHORDS_NOTE.to_string(), HeadingStyle::Dim),
            GridLine::Rule {
                edge: Edge::Top,
                count,
            },
            GridLine::Row {
                label: labels::MSG_CHORD_ROW_LABEL.to_string(),
                cells: cells(&|index| (index + 1).to_string()),
                selected: Some(step),
                bold: true,
            },
        ];
        for line in (0..GAUGE_LINES).rev() {
            let gauge = cells(&|index| {
                gauge_cell(rows.chords[index], line, Resolution::Halves).to_string()
            });
            lines.push(row("", gauge, None));
        }
        let numerals = cells(&|index| Self::numeral(app, &rows, index));
        lines.push(row(
            labels::MSG_NUMERAL_ROW_LABEL,
            numerals,
            selected(CHORD_ROW),
        ));
        let names = cells(&|index| Self::in_words(app, &rows, index).name());
        lines.push(row(labels::MSG_CHORD_NAME_ROW_LABEL, names, None));
        lines.push(GridLine::Rule {
            edge: Edge::Between,
            count,
        });
        let accidentals =
            cells(&|index| accidental_mark(rows.accidentals[index].as_deref()).to_string());
        lines.push(row(
            labels::MSG_PROGRESSION_ACCIDENTAL_ROW_LABEL,
            accidentals,
            selected(ACCIDENTAL_ROW),
        ));
        let qualities = cells(&|index| rows.qualities[index].clone().unwrap_or_default());
        lines.push(row(
            labels::MSG_PROGRESSION_QUALITY_ROW_LABEL,
            qualities,
            selected(QUALITY_ROW),
        ));
        let tensions = cells(&|index| tensions_text(&rows.tensions[index]));
        lines.push(row(
            labels::MSG_PROGRESSION_TENSIONS_ROW_LABEL,
            tensions,
            selected(TENSION_ROW),
        ));
        let scales = cells(&|index| scale_text(rows.scales[index].as_deref()));
        lines.push(row(
            labels::MSG_PROGRESSION_SCALE_ROW_LABEL,
            scales,
            selected(SCALE_ROW),
        ));
        let inversions = cells(&|index| {
            rows.inversions[index].map_or(String::new(), |inversion| inversion.to_string())
        });
        lines.push(row(
            labels::MSG_INVERSION_ROW_LABEL,
            inversions,
            selected(INVERSION_ROW),
        ));
        lines.push(GridLine::Rule {
            edge: Edge::Bottom,
            count,
        });
        lines
    }

    fn key_entries(&self) -> &'static [StepKeyEntry<Self>] {
        KEY_ENTRIES
    }

    fn move_between_rows(&mut self, _app: &mut App, key: &str) {
        self.edited_row = stepped_place(self.edited_row, EDITED_ROWS, arrow_step(key));
    }

    fn add_step(&mut self, app: &mut App, step: usize) {
        let mut rows = self.rows(app);
        rows.chords.insert(step, MIN_PROGRESSION_DEGREE);
        rows.accidentals.insert(step, None);
        rows.qualities.insert(step, None);
        rows.tensions.insert(step, Vec::new());
        rows.scales.insert(step, None);
        rows.inversions.insert(step, None);
        self.store(app, rows);
    }

    fn remove_step(&mut self, app: &mut App, step: usize) {
        let mut rows = self.rows(app);
        rows.chords.remove(step);
        rows.accidentals.remove(step);
        rows.qualities.remove(step);
        rows.tensions.remove(step);
        rows.scales.remove(step);
        rows.inversions.remove(step);
        self.store(app, rows);
    }
}

const SHARP: &str = "#";

const MAJOR_SHAPE: [i64; 7] = [0, 2, 4, 5, 7, 9, 11];
