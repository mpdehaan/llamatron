// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A Chords generator's progression: each chord's degree as a gauge, its Roman
//! numeral and its name in the song's scale, and under them the rows that change it: its sharp or flat, its quality, its
//! tensions, the scale it borrows and its inversion. Up and Down choose the row the keys edit.

mod keys;
mod picking;
mod shown;

use llamatron_model::file::data::Data;
use llamatron_model::schema::tables::file_format::TENSIONS;
use llamatron_model::schema::tables::limits::{
    MAX_PROGRESSION_CHORDS, MAX_PROGRESSION_DEGREE, MIN_PROGRESSION_CHORDS, MIN_PROGRESSION_DEGREE,
};
use llamatron_names::{file_format, fill, generator_names};
use llamatron_strings::{labels, messages, named};

use self::keys::OFFERS;
use self::shown::{accidental_mark, scale_shown, tensions_shown};
use crate::document::history::Renames;
use crate::keybindings::{Binding, ChordsEditor as Keys, KeyClass};
use crate::keys::stepping::{arrow_step, stepped_place};
use crate::page_core::app::App;
use crate::page_core::page::{
    editing_caption, follow_name, item_crumb, named_exists, Identity, Named,
};
use crate::pages::generators::plugin_editor::caption_word;
use crate::pages::one_row_editor::{OneRow, RowWindow, StepOffer};
use crate::screen::themes::{self, Color};
use crate::widgets::controls::vertical_gauge::{gauge_cell, Resolution};
use crate::widgets::grids::row_grid::{GridLine, HeadingLook};
use crate::widgets::panels::frame::Edge;

const CELL_WIDTH: usize = 7;
const CHORD_ROW: usize = 0;
const ACCIDENTAL_ROW: usize = 1;
const QUALITY_ROW: usize = 2;
const TENSION_ROW: usize = 3;
const SCALE_ROW: usize = 4;
const INVERSION_ROW: usize = 5;
const EDITED_ROWS: usize = 6;

/// The rows whose choices stop at both ends rather than going round, and those a dialog chooses on.
const STOPPING_ROWS: [usize; 3] = [QUALITY_ROW, TENSION_ROW, SCALE_ROW];
const GAUGE_LINES: i64 = (MAX_PROGRESSION_DEGREE + 1) / 2;
const FIGURE_DEGREE: i64 = 1;
const CELL_ROOM: usize = 5;

/// The sharp and the flat a #/b cell steps through after none.
const ACCIDENTAL_CYCLE: [&str; 2] = [
    file_format::Accidental::SHARP,
    file_format::Accidental::FLAT,
];

pub struct ChordsEditor {
    pub section: &'static str,
    pub name: String,
    /// The row the keys edit.
    pub edited_row: usize,
}

/// A progression's rows, each as long as its chords: the degrees, then each row beside them.
struct Rows {
    chords: Vec<i64>,
    accidentals: Vec<Option<String>>,
    qualities: Vec<Option<String>>,
    tensions: Vec<Vec<String>>,
    scales: Vec<Option<String>>,
    inversions: Vec<Option<i64>>,
}

fn texts_lined_up(value: Option<&Data>, count: usize) -> Vec<Option<String>> {
    let listed = value
        .and_then(Data::as_list)
        .map(<[Data]>::to_vec)
        .unwrap_or_default();
    (0..count)
        .map(|place| listed.get(place).and_then(Data::as_str).map(str::to_string))
        .collect()
}

fn row_written<T>(values: &[Option<T>], written: impl Fn(&T) -> Data) -> Option<Data> {
    if values.iter().all(Option::is_none) {
        return None;
    }
    Some(Data::List(
        values
            .iter()
            .map(|value| value.as_ref().map_or(Data::Null, &written))
            .collect(),
    ))
}

impl ChordsEditor {
    fn written(&self, app: &App, setting: &str) -> Option<Data> {
        match app
            .document
            .get_setlist()
            .get_generator(self.section, &self.name)
        {
            Some(settings) => settings
                .get_written(setting)
                .filter(|value| !value.is_null())
                .cloned(),
            _ => None,
        }
    }

    fn rows(&self, app: &App) -> Rows {
        let chords: Vec<i64> = self
            .written(app, generator_names::CHORDS)
            .as_ref()
            .and_then(Data::as_list)
            .map_or(vec![1], |chords| {
                chords
                    .iter()
                    .filter_map(Data::as_whole)
                    .map(|whole| whole as i64)
                    .collect()
            });
        let count = chords.len();
        let tensions_data = self.written(app, generator_names::TENSIONS);
        let tensions_listed = tensions_data
            .as_ref()
            .and_then(Data::as_list)
            .map(<[Data]>::to_vec)
            .unwrap_or_default();
        let tensions = (0..count)
            .map(|place| {
                let held: Vec<String> = tensions_listed.get(place).and_then(Data::as_list).map_or(
                    Vec::new(),
                    |items| {
                        items
                            .iter()
                            .filter_map(Data::as_str)
                            .map(str::to_string)
                            .collect()
                    },
                );
                TENSIONS
                    .iter()
                    .map(|(tension, _)| tension.to_string())
                    .filter(|tension| held.contains(tension))
                    .collect()
            })
            .collect();
        let inversions_data = self.written(app, generator_names::INVERSIONS);
        let inversions_listed = inversions_data
            .as_ref()
            .and_then(Data::as_list)
            .map(<[Data]>::to_vec)
            .unwrap_or_default();
        Rows {
            accidentals: texts_lined_up(
                self.written(app, generator_names::ACCIDENTALS).as_ref(),
                count,
            ),
            qualities: texts_lined_up(
                self.written(app, generator_names::QUALITIES).as_ref(),
                count,
            ),
            scales: texts_lined_up(
                self.written(app, file_format::Section::SCALES).as_ref(),
                count,
            ),
            inversions: (0..count)
                .map(|place| inversions_listed.get(place).and_then(Data::as_i64))
                .collect(),
            tensions,
            chords,
        }
    }

    fn store(&self, app: &mut App, rows: Rows) {
        let (section, name) = (self.section, self.name.clone());
        let text = |text: &String| Data::Text(text.clone());
        let tensions: Vec<Option<Vec<String>>> = rows
            .tensions
            .into_iter()
            .map(|held| if held.is_empty() { None } else { Some(held) })
            .collect();
        let written = [
            (
                generator_names::CHORDS,
                Some(Data::List(
                    rows.chords
                        .iter()
                        .map(|degree| Data::whole(*degree))
                        .collect(),
                )),
            ),
            (
                generator_names::ACCIDENTALS,
                row_written(&rows.accidentals, text),
            ),
            (
                generator_names::INVERSIONS,
                row_written(&rows.inversions, |inversion| Data::whole(*inversion)),
            ),
            (
                file_format::Section::SCALES,
                row_written(&rows.scales, text),
            ),
            (
                generator_names::QUALITIES,
                row_written(&rows.qualities, text),
            ),
            (
                generator_names::TENSIONS,
                row_written(&tensions, |held| {
                    Data::List(
                        held.iter()
                            .map(|tension| Data::Text(tension.clone()))
                            .collect(),
                    )
                }),
            ),
        ];
        app.document.change_set(|setlist| {
            if let Some(settings) = setlist.get_generator_mut(section, &name) {
                for (setting, value) in written {
                    settings.set_written(setting, value);
                }
            }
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

    fn most(&self) -> i64 {
        MAX_PROGRESSION_DEGREE
    }

    fn most_steps(&self) -> usize {
        MAX_PROGRESSION_CHORDS as usize
    }

    fn fewest_steps(&self) -> usize {
        MIN_PROGRESSION_CHORDS as usize
    }

    fn insert(&self) -> &'static Binding {
        &Keys::INSERT_STEP
    }

    fn remove(&self) -> &'static Binding {
        &Keys::REMOVE_STEP
    }

    fn steps_values(&self) -> bool {
        false
    }

    fn move_binding(&self) -> &'static Binding {
        &Keys::MOVE
    }

    fn values(&self, app: &App) -> Vec<Option<i64>> {
        self.rows(app).chords.into_iter().map(Some).collect()
    }

    fn resting(&self, app: &App, step: usize) -> String {
        let rows = self.rows(app);
        let place = named(
            messages::MSG_RESTING_CHORD,
            &[(fill::CHORD, (step + 1).into())],
        );
        Self::in_words(app, &rows, step).resting(&place)
    }

    fn lines(
        &self,
        app: &App,
        heading: &dyn Fn(String, HeadingLook) -> GridLine,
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
        // Each row's cells, one a place in the window, by what the row shows at a place.
        let cells = |text: &dyn Fn(usize) -> String| -> Vec<(usize, String)> {
            (first..last).map(|place| (place, text(place))).collect()
        };
        let mut lines = vec![
            heading(messages::MSG_CHORDS_NOTE.to_string(), HeadingLook::Dim),
            GridLine::Rule {
                edge: Edge::Top,
                count,
            },
            GridLine::Row {
                label: labels::MSG_CHORD_ROW_LABEL.to_string(),
                cells: cells(&|place| (place + 1).to_string()),
                selected: Some(step),
                bold: true,
            },
        ];
        for line in (0..GAUGE_LINES).rev() {
            let gauge = cells(&|place| {
                gauge_cell(rows.chords[place], line, Resolution::Halves).to_string()
            });
            lines.push(row("", gauge, None));
        }
        let numerals = cells(&|place| Self::numeral(app, &rows, place));
        lines.push(row(
            labels::MSG_NUMERAL_ROW_LABEL,
            numerals,
            selected(CHORD_ROW),
        ));
        let names = cells(&|place| Self::in_words(app, &rows, place).name());
        lines.push(row(labels::MSG_CHORD_NAME_ROW_LABEL, names, None));
        lines.push(GridLine::Rule {
            edge: Edge::Between,
            count,
        });
        let accidentals =
            cells(&|place| accidental_mark(rows.accidentals[place].as_deref()).to_string());
        lines.push(row(
            labels::MSG_PROGRESSION_ACCIDENTAL_ROW_LABEL,
            accidentals,
            selected(ACCIDENTAL_ROW),
        ));
        let qualities = cells(&|place| rows.qualities[place].clone().unwrap_or_default());
        lines.push(row(
            labels::MSG_PROGRESSION_QUALITY_ROW_LABEL,
            qualities,
            selected(QUALITY_ROW),
        ));
        let tensions = cells(&|place| tensions_shown(&rows.tensions[place]));
        lines.push(row(
            labels::MSG_PROGRESSION_TENSIONS_ROW_LABEL,
            tensions,
            selected(TENSION_ROW),
        ));
        let scales = cells(&|place| scale_shown(rows.scales[place].as_deref()));
        lines.push(row(
            labels::MSG_PROGRESSION_SCALE_ROW_LABEL,
            scales,
            selected(SCALE_ROW),
        ));
        let inversions = cells(&|place| {
            rows.inversions[place].map_or(String::new(), |inversion| inversion.to_string())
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

    fn offers(&self) -> &'static [StepOffer<Self>] {
        OFFERS
    }

    /// Up and Down: the row of the step's chord the cursor edits.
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

    fn remove_step_here(&mut self, app: &mut App, step: usize) {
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

/// How a named progression writes a flat and a sharp before a numeral, and the half steps each moves it.
const SHARP_WRITTEN: &str = "#";

/// The major scale's half steps, which a named progression's numerals are counted along.
const MAJOR_SHAPE: [i64; 7] = [0, 2, 4, 5, 7, 9, 11];
