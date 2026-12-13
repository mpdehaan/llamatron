// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The page that edits the bar of strokes of an Accompaniment generator, and the field that opens it.

use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::plain::PlainValue;
use llamatron_core::editing::word::ClosedSet;
use llamatron_model::file::constants::file_format::{StrokeWords, STROKES};
use llamatron_model::objects::choices::guitar_stroke::GuitarStroke;
use llamatron_model::objects::generators::accompaniment::{self, ACCENTS, BAR, CELL, CELL_LENGTHS};
use llamatron_model::objects::generators::constants::generators;
use llamatron_model::objects::generators::GeneratorSettings;
use llamatron_session::document::history::Renames;
use llamatron_session::drawing::frame::FrameEdge;
use llamatron_session::drawing::row_grid::{HeadingStyle, RowGridLine, VisibleRowSteps};
use llamatron_strings::messages;

use crate::dialogs::{PickerDialog, PickerOption};
use crate::fields::field::{stepped, Field};
use crate::fields::settings_target::SettingsTarget;
use crate::keybindings::{Binding, GuitarBarEditor as Keys, KeyClass};
use crate::keys::stepping::StepWay;
use crate::page_core::page::{HasKeyClass, Identity};
use crate::pages::generators::generator_editor::caption_word;
use crate::pages::generators::generator_ref::GeneratorRef;
use crate::pages::one_row_editor::{on_every_step, OneRow, OneRowEditor, StepKeyEntry};
use crate::prelude::*;
use crate::screen::themes::{self, Color};
use crate::tables::choices::guitar_bars::{ReadyBar, DEFAULT_READY_BAR, READY_BARS};

const CELL_WIDTH: usize = 3;
const MAX_CELLS: usize = 32;

#[derive(Clone, PartialEq)]
pub(crate) struct GuitarBar {
    pub(crate) strokes: Vec<String>,
    pub(crate) accents: Vec<bool>,
    pub(crate) cell: String,
}

/// A step's stroke shown one way, or its word where no stroke has it.
fn stroke_text(word: &str, shown: fn(GuitarStroke) -> &'static str) -> String {
    let stroke = GuitarStroke::from_word(word);
    stroke.map_or(word.to_string(), |stroke| shown(stroke).to_string())
}

impl GuitarBar {
    pub(crate) fn ready(ready: &ReadyBar) -> GuitarBar {
        let mut strokes = Vec::new();
        for stroke in ready.strokes {
            strokes.push(stroke.to_string());
        }
        GuitarBar { strokes, accents: ready.accents.to_vec(), cell: ready.cell.to_string() }
    }

    /// The bar an Accompaniment's settings play: its strokes, its accents and its cell, each the folk strum's where
    /// the Accompaniment writes none.
    pub(crate) fn of(settings: &GeneratorSettings) -> GuitarBar {
        GuitarBar {
            strokes: accompaniment::bar(settings),
            accents: accompaniment::accents(settings),
            cell: settings.get(&CELL).as_written().to_string(),
        }
    }

    /// The name of the ready-made bar the bar matches, as the picker shows it.
    pub(crate) fn ready_shown_name(&self) -> Option<&'static str> {
        READY_BARS.iter().find(|ready| GuitarBar::ready(ready) == *self).map(|ready| ready.shown)
    }
}

#[derive(Clone)]
pub(crate) struct GuitarBarEditor {
    pub(crate) generator_ref: GeneratorRef,
}

impl GuitarBarEditor {
    fn bar(&self, app: &App) -> GuitarBar {
        let settings = self.generator_ref.settings(&app.session.document);
        settings.map_or_else(
            || GuitarBar::ready(&DEFAULT_READY_BAR),
            |settings| GuitarBar::of(&settings),
        )
    }

    fn store(&self, app: &mut App, bar: GuitarBar) {
        let strokes = bar.strokes.into_iter().map(Data::Text).collect();
        let accents = bar.accents.into_iter().map(Data::Bool).collect();
        self.generator_ref.change(app, |settings| {
            settings.set(&BAR, Some(Data::List(strokes)))?;
            settings.set(&ACCENTS, Some(Data::List(accents)))?;
            settings.store(CELL.id(), &PlainValue::Text(bar.cell))
        });
    }

    fn pick_ready_bar(&self, app: &mut App, bar: &GuitarBar) {
        let options: Vec<String> = READY_BARS.iter().map(|ready| ready.shown.to_string()).collect();
        let current =
            READY_BARS.iter().position(|ready| GuitarBar::ready(ready) == *bar).unwrap_or(0);
        let page = GuitarBarEditor { generator_ref: self.generator_ref.clone() };
        let mut picks = Vec::new();
        for (shown, ready) in options.iter().zip(READY_BARS) {
            picks.push(PickerOption::of(shown, GuitarBar::ready(ready)));
        }
        let dialog = PickerDialog::running(
            labels::MSG_READY_BARS_TITLE,
            picks,
            current,
            move |app: &mut App, ready: &GuitarBar| page.store(app, ready.clone()),
        );
        app.show_dialog(Box::new(dialog));
    }
}

impl HasKeyClass for GuitarBarEditor {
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
        self.generator_ref.exists(&app.session.document)
    }

    fn crumbs(&self, _app: &App) -> Vec<String> {
        self.generator_ref.crumbs(labels::Crumb::STROKES)
    }

    fn caption(&self, app: &App) -> Option<String> {
        Some(self.generator_ref.caption(app, caption_word(generators::ACCOMPANIMENT)))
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
        heading: &dyn Fn(String, HeadingStyle) -> RowGridLine,
        window: VisibleRowSteps,
    ) -> Vec<RowGridLine> {
        let VisibleRowSteps { first, last, step, .. } = window;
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
                named(messages::MSG_GUITAR_BAR_NOTE, &[(fill::CELL, bar.cell.as_str().into())]),
                HeadingStyle::Dim,
            ),
            RowGridLine::Drawn(Text::plain(&named(
                note,
                &[(fill::NUMBER, (step + 1).into()), (fill::STROKE, stroke.as_str().into())],
            ))),
            RowGridLine::Drawn(Text::default()),
            RowGridLine::Rule { edge: FrameEdge::Top, count },
            RowGridLine::Row {
                label: labels::MSG_CELL_ROW_LABEL.to_string(),
                cells: (first..last).map(|place| (place, (place + 1).to_string())).collect(),
                selected: None,
                bold: true,
            },
            RowGridLine::Rule { edge: FrameEdge::Between, count },
            RowGridLine::Row {
                label: labels::MSG_STROKE_ROW_LABEL.to_string(),
                cells: (first..last)
                    .map(|place| (place, stroke_text(&bar.strokes[place], GuitarStroke::mark)))
                    .collect(),
                selected: Some(step),
                bold: false,
            },
            RowGridLine::Row {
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
            RowGridLine::Rule { edge: FrameEdge::Bottom, count },
        ]
    }

    fn key_entries(&self) -> &'static [StepKeyEntry<Self>] {
        KEY_ENTRIES
    }

    fn add_step(&mut self, app: &mut App, step: usize) {
        let mut bar = self.bar(app);
        bar.strokes.insert(step, StrokeWords::NOTHING.to_string());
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
        action: |row, app, press| row.step_stroke(app, press.step, StepWay::Back),
    },
    StepKeyEntry {
        binding: &Keys::MORE,
        when: on_every_step,
        action: |row, app, press| row.step_stroke(app, press.step, StepWay::Forward),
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
    fn step_stroke(&mut self, app: &mut App, step: usize, way: StepWay) {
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

/// An Accompaniment's bar of strokes, shown by the name of the ready-made bar it is, else as a bar of its own, ENTER
/// opening its editor.
pub(crate) fn guitar_bar_field(app: &App, generator_ref: &GeneratorRef) -> Field {
    let editor = GuitarBarEditor { generator_ref: generator_ref.clone() };
    let bar = editor.bar(app);
    let name = bar.ready_shown_name().unwrap_or(labels::MSG_OWN_BAR);
    Field::opener(BAR.label(), name)
        .on_open(move |app| app.show_page(Box::new(OneRowEditor::new(editor.clone()))))
}
