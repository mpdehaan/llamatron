// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The page that edits the bar of strokes of an Accompaniment generator.

use llamatron_model::objects::choices::guitar_stroke::GuitarStroke;
use llamatron_model::objects::generators::accompaniment::AccompanimentSettings;
use llamatron_model::objects::generators::GeneratorSettings;
use llamatron_model::objects::named_choice::NamedChoice;
use llamatron_names::file_format::{Stroke, STROKES};
use llamatron_names::{fill, generator_names};
use llamatron_strings::{labels, marks, messages, named};

use crate::dialogs::{ChoiceDialog, Pick};
use crate::document::history::Renames;
use crate::fields::field::stepped;
use crate::fields::settings_target::SettingsTarget;
use crate::keybindings::{Binding, GuitarBarEditor as Keys, KeyClass};
use crate::keys::stepping::Step;
use crate::page_core::app::App;
use crate::page_core::page::{Identity, Named};
use crate::pages::generators::generator_editor::caption_word;
use crate::pages::generators::generator_ref::GeneratorRef;
use crate::pages::one_row_editor::{on_every_step, OneRow, RowWindow, StepKeyEntry};
use crate::screen::text::Text;
use crate::screen::themes::{self, Color};
use crate::tables::choices::guitar_bars::{ReadyBar, DEFAULT_READY_BAR, READY_BARS};
use crate::widgets::grids::row_grid::{GridLine, HeadingStyle};
use crate::widgets::panels::frame::Edge;

const CELL_WIDTH: usize = 3;
const MAX_CELLS: usize = 32;
const CELL_LENGTHS: [&str; 5] = ["1/4", "1/8", "1/16", "1/12", "1/32"];

#[derive(Clone, PartialEq)]
pub struct GuitarBar {
    pub strokes: Vec<String>,
    pub accents: Vec<bool>,
    pub cell: String,
}

/// A step's stroke shown one way, or its word where no stroke has it.
fn stroke_text(word: &str, shown: fn(GuitarStroke) -> &'static str) -> String {
    let stroke = GuitarStroke::named(word);
    stroke.map_or(word.to_string(), |stroke| shown(stroke).to_string())
}

impl GuitarBar {
    pub fn ready(ready: &ReadyBar) -> GuitarBar {
        let mut strokes = Vec::new();
        for stroke in ready.strokes {
            strokes.push(stroke.to_string());
        }
        GuitarBar {
            strokes,
            accents: ready.accents.to_vec(),
            cell: ready.cell.to_string(),
        }
    }

    /// The bar an Accompaniment's settings play: its strokes, its accents and its cell, each the folk strum's where
    /// the Accompaniment writes none.
    pub fn of(settings: &GeneratorSettings) -> GuitarBar {
        let default = GuitarBar::ready(&DEFAULT_READY_BAR);
        GuitarBar {
            strokes: settings.bar(),
            accents: settings.accents(),
            cell: settings.own_cell().unwrap_or(default.cell),
        }
    }

    /// The name of the ready-made bar the bar matches, as the picker shows it.
    pub fn ready_shown_name(&self) -> Option<&'static str> {
        READY_BARS
            .iter()
            .find(|ready| GuitarBar::ready(ready) == *self)
            .map(|ready| ready.shown)
    }
}

pub struct GuitarBarEditor {
    pub generator_ref: GeneratorRef,
}

impl GuitarBarEditor {
    fn bar(&self, app: &App) -> GuitarBar {
        let settings = self.generator_ref.settings(&app.document);
        settings.map_or_else(
            || GuitarBar::ready(&DEFAULT_READY_BAR),
            |settings| GuitarBar::of(&settings),
        )
    }

    fn store(&self, app: &mut App, bar: GuitarBar) {
        self.generator_ref.change(app, |settings| {
            settings.set_bar(Some(bar.strokes))?;
            settings.set_bar_accents(Some(bar.accents))?;
            settings.set_cell(Some(bar.cell))
        });
    }

    fn pick_ready_bar(&self, app: &mut App, bar: &GuitarBar) {
        let options: Vec<String> = READY_BARS
            .iter()
            .map(|ready| ready.shown.to_string())
            .collect();
        let current = READY_BARS
            .iter()
            .position(|ready| GuitarBar::ready(ready) == *bar)
            .unwrap_or(0);
        let page = GuitarBarEditor {
            generator_ref: self.generator_ref.clone(),
        };
        let mut picks = Vec::new();
        for (shown, ready) in options.iter().zip(READY_BARS) {
            picks.push(Pick::of(shown, GuitarBar::ready(ready)));
        }
        let dialog = ChoiceDialog::running(
            labels::MSG_READY_BARS_TITLE,
            picks,
            current,
            move |app: &mut App, ready: &GuitarBar| page.store(app, ready.clone()),
        );
        app.show_dialog(Box::new(dialog));
    }
}

impl Named for GuitarBarEditor {
    fn name(&self) -> &'static str {
        "GuitarBarEditor"
    }

    fn class(&self) -> &'static KeyClass {
        &Keys::CLASS
    }
}

impl Identity for GuitarBarEditor {
    fn follow_renames(&mut self, renames: &Renames) {
        self.generator_ref.follow_renames(renames);
    }

    fn still_exists(&self, app: &App) -> bool {
        self.generator_ref.exists(&app.document)
    }

    fn crumbs(&self, _app: &App) -> Vec<String> {
        self.generator_ref.crumbs(labels::Crumb::STROKES)
    }

    fn caption(&self, app: &App) -> Option<String> {
        Some(
            self.generator_ref
                .caption(app, caption_word(generator_names::ACCOMPANIMENT)),
        )
    }

    fn theme(&self) -> Option<Color> {
        Some(themes::GENERATORS)
    }
}

impl OneRow for GuitarBarEditor {
    fn cell_width(&self) -> usize {
        CELL_WIDTH
    }

    fn max_value(&self) -> i64 {
        1
    }

    fn max_steps(&self) -> usize {
        MAX_CELLS
    }

    fn insert(&self) -> &'static Binding {
        &Keys::INSERT_CELL
    }

    fn remove(&self) -> &'static Binding {
        &Keys::REMOVE_CELL
    }

    fn steps_text(&self) -> &'static str {
        marks::MSG_CELLS_SHOWN
    }

    fn edits_numbers(&self) -> bool {
        false
    }

    fn move_binding(&self) -> &'static Binding {
        &Keys::MOVE
    }

    fn values(&self, app: &App) -> Vec<Option<i64>> {
        vec![Some(0); self.bar(app).strokes.len()]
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
        let bar = self.bar(app);
        let count = last - first;
        let note = if bar.accents[step] {
            messages::MSG_GUITAR_CELL_ACCENTED_NOTE
        } else {
            messages::MSG_GUITAR_CELL_NOTE
        };
        let stroke = stroke_text(&bar.strokes[step], GuitarStroke::shown_name);
        vec![
            heading(
                named(
                    messages::MSG_GUITAR_BAR_NOTE,
                    &[(fill::CELL, bar.cell.as_str().into())],
                ),
                HeadingStyle::Dim,
            ),
            GridLine::Drawn(Text::plain(&named(
                note,
                &[
                    (fill::NUMBER, (step + 1).into()),
                    (fill::STROKE, stroke.as_str().into()),
                ],
            ))),
            GridLine::Drawn(Text::default()),
            GridLine::Rule {
                edge: Edge::Top,
                count,
            },
            GridLine::Row {
                label: labels::MSG_CELL_ROW_LABEL.to_string(),
                cells: (first..last)
                    .map(|place| (place, (place + 1).to_string()))
                    .collect(),
                selected: None,
                bold: true,
            },
            GridLine::Rule {
                edge: Edge::Between,
                count,
            },
            GridLine::Row {
                label: labels::MSG_STROKE_ROW_LABEL.to_string(),
                cells: (first..last)
                    .map(|place| (place, stroke_text(&bar.strokes[place], GuitarStroke::mark)))
                    .collect(),
                selected: Some(step),
                bold: false,
            },
            GridLine::Row {
                label: labels::MSG_ACCENT_ROW_LABEL.to_string(),
                cells: (first..last)
                    .map(|place| {
                        (
                            place,
                            if bar.accents[place] {
                                marks::MSG_TOGGLE_ON
                            } else {
                                marks::MSG_TOGGLE_OFF
                            }
                            .to_string(),
                        )
                    })
                    .collect(),
                selected: None,
                bold: false,
            },
            GridLine::Rule {
                edge: Edge::Bottom,
                count,
            },
        ]
    }

    fn key_entries(&self) -> &'static [StepKeyEntry<Self>] {
        KEY_ENTRIES
    }

    fn add_step(&mut self, app: &mut App, step: usize) {
        let mut bar = self.bar(app);
        bar.strokes.insert(step, Stroke::NOTHING.to_string());
        let accented = false;
        bar.accents.insert(step, accented);
        self.store(app, bar);
    }

    fn remove_step(&mut self, app: &mut App, step: usize) {
        let mut bar = self.bar(app);
        bar.strokes.remove(step);
        bar.accents.remove(step);
        self.store(app, bar);
    }
}

static KEY_ENTRIES: &[StepKeyEntry<GuitarBarEditor>] = &[
    StepKeyEntry {
        binding: &Keys::LESS,
        when: on_every_step,
        action: |row, app, press| row.step_stroke(app, press.step, Step::Back),
    },
    StepKeyEntry {
        binding: &Keys::MORE,
        when: on_every_step,
        action: |row, app, press| row.step_stroke(app, press.step, Step::Forward),
    },
    StepKeyEntry {
        binding: &Keys::ACCENT,
        when: on_every_step,
        action: |row, app, press| row.switch_accent(app, press.step),
    },
    StepKeyEntry {
        binding: &Keys::CELL_LENGTH,
        when: on_every_step,
        action: |row, app, _| row.next_cell_length(app),
    },
    StepKeyEntry {
        binding: &Keys::READY_BARS,
        when: on_every_step,
        action: |row, app, _| row.pick_ready(app),
    },
];

impl GuitarBarEditor {
    fn step_stroke(&mut self, app: &mut App, step: usize, way: Step) {
        let mut bar = self.bar(app);
        let strokes: Vec<String> = STROKES.iter().map(|stroke| stroke.to_string()).collect();
        bar.strokes[step] = stepped(&strokes, &bar.strokes[step], way.offset());
        self.store(app, bar);
    }

    fn switch_accent(&mut self, app: &mut App, step: usize) {
        let mut bar = self.bar(app);
        bar.accents[step] = !bar.accents[step];
        self.store(app, bar);
    }

    fn next_cell_length(&mut self, app: &mut App) {
        let mut bar = self.bar(app);
        bar.cell = match CELL_LENGTHS.iter().position(|length| *length == bar.cell) {
            Some(place) => CELL_LENGTHS[(place + 1) % CELL_LENGTHS.len()].to_string(),
            None => CELL_LENGTHS[0].to_string(),
        };
        self.store(app, bar);
    }

    fn pick_ready(&mut self, app: &mut App) {
        let bar = self.bar(app);
        self.pick_ready_bar(app, &bar);
    }
}
