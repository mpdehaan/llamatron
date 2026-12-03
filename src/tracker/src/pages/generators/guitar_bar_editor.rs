// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A Guitarify's bar: a stroke a cell, each accented or not, and how long
//! a cell lasts.

use llamatron_model::file::data::Data;
use llamatron_names::file_format::{Stroke, STROKES};
use llamatron_names::{file_format, fill, generator_names};
use llamatron_strings::{labels, marks, messages, named};

use crate::dialogs::{ChoiceDialog, Pick};
use crate::document::history::Renames;
use crate::document::settings::named_in;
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
const MOST_CELLS: usize = 32;
/// The cell lengths S steps through, in order.
const CELL_LENGTHS: [&str; 5] = ["1/4", "1/8", "1/16", "1/12", "1/32"];

/// A bar of strokes: a stroke a cell, whether each is accented, and how long a cell lasts.
#[derive(Clone, PartialEq)]
pub struct GuitarBar {
    pub strokes: Vec<String>,
    pub accents: Vec<bool>,
    pub cell: String,
}

/// A written value as text.
fn text_of(value: &Data) -> String {
    value
        .as_str()
        .map_or_else(|| format!("{value:?}"), str::to_string)
}

/// Whether each of a bar's strokes is accented, from the accents written: a stroke they do not reach is not.
fn accents_of(written: Option<&[Data]>, strokes: usize) -> Vec<bool> {
    let written = written.unwrap_or(&[]);
    let mut accents = Vec::new();
    for place in 0..strokes {
        accents.push(written.get(place).is_some_and(Data::is_true));
    }
    accents
}

impl GuitarBar {
    /// A ready-made bar.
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

    /// A Guitarify's bar as its settings hold it, the default ready-made bar where they leave it out.
    pub fn of(written: &dyn Fn(&str) -> Option<Data>) -> GuitarBar {
        let default = GuitarBar::ready(&DEFAULT_READY_BAR);
        let bar = written(file_format::GuitarifySetting::BAR);
        let accents = written(file_format::GuitarifySetting::ACCENTS);
        let nothing_written = bar.is_none() && accents.is_none();
        let strokes = match bar.as_ref().and_then(Data::as_list) {
            Some(strokes) => strokes.iter().map(text_of).collect(),
            None => default.strokes,
        };
        let accents = if nothing_written {
            default.accents
        } else {
            accents_of(accents.as_ref().and_then(Data::as_list), strokes.len())
        };
        let cell = written(file_format::GuitarifySetting::CELL);
        GuitarBar {
            strokes,
            accents,
            cell: cell.map_or(default.cell, |cell| text_of(&cell)),
        }
    }

    /// The name of the ready-made bar the bar is, where it is one.
    pub fn ready_name(&self) -> Option<&'static str> {
        READY_BARS
            .iter()
            .find(|ready| GuitarBar::ready(ready) == *self)
            .map(|ready| ready.name)
    }
}

/// The bar of strokes of a guitarify, a named one or one built into a track or a clip.
pub struct GuitarBarEditor {
    pub generator_ref: GeneratorRef,
}

impl GuitarBarEditor {
    fn bar(&self, app: &App) -> GuitarBar {
        GuitarBar::of(&|name| {
            self.generator_ref
                .stored_value(&app.document, name)
                .cloned()
                .filter(|value| !value.is_null())
        })
    }

    /// Store the bar's strokes, accents and cell, as one edit of the set.
    fn store(&self, app: &mut App, bar: GuitarBar) {
        let strokes = Data::List(bar.strokes.into_iter().map(Data::Text).collect());
        let accents = Data::List(bar.accents.into_iter().map(Data::Bool).collect());
        let written = vec![
            (file_format::GuitarifySetting::BAR, Some(strokes)),
            (file_format::GuitarifySetting::ACCENTS, Some(accents)),
            (
                file_format::GuitarifySetting::CELL,
                Some(Data::Text(bar.cell)),
            ),
        ];
        self.generator_ref.write_all(app, written);
    }

    /// Ask which ready-made bar to take, opening on the one the bar is now where it is one, and take its cells.
    fn pick_ready_bar(&self, app: &mut App, bar: &GuitarBar) {
        let options: Vec<String> = READY_BARS
            .iter()
            .map(|ready| named_in(labels::MSG_READY_BAR_NAMES, ready.name))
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
                .caption(app, caption_word(generator_names::GUITARIFY)),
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

    fn most(&self) -> i64 {
        1
    }

    fn most_steps(&self) -> usize {
        MOST_CELLS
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

    fn steps_values(&self) -> bool {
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
        let stroke = named_in(labels::MSG_GUITAR_STROKE_NAMES, &bar.strokes[step]);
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
                    .map(|place| {
                        (
                            place,
                            named_in(marks::MSG_STROKE_MARKS, &bar.strokes[place]),
                        )
                    })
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
        OFFERS
    }

    fn add_step(&mut self, app: &mut App, step: usize) {
        let mut bar = self.bar(app);
        bar.strokes.insert(step, Stroke::NOTHING.to_string());
        let accented = false;
        bar.accents.insert(step, accented);
        self.store(app, bar);
    }

    fn remove_step_here(&mut self, app: &mut App, step: usize) {
        let mut bar = self.bar(app);
        bar.strokes.remove(step);
        bar.accents.remove(step);
        self.store(app, bar);
    }
}

/// The guitar bar editor's own keys: `[` and `]` step the cell's stroke, and keys switch its accent, step the cells'
/// length and pick a ready bar.
static OFFERS: &[StepKeyEntry<GuitarBarEditor>] = &[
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
    /// `[` or `]`: the stroke before or after the cell's.
    fn step_stroke(&mut self, app: &mut App, step: usize, way: Step) {
        let mut bar = self.bar(app);
        let strokes: Vec<String> = STROKES.iter().map(|stroke| stroke.to_string()).collect();
        bar.strokes[step] = stepped(&strokes, &bar.strokes[step], way.offset());
        self.store(app, bar);
    }

    /// The cell's accent switched on or off.
    fn switch_accent(&mut self, app: &mut App, step: usize) {
        let mut bar = self.bar(app);
        bar.accents[step] = !bar.accents[step];
        self.store(app, bar);
    }

    /// The cells' length stepped to the next, from the first after the last, or to the first where it is none of them.
    fn next_cell_length(&mut self, app: &mut App) {
        let mut bar = self.bar(app);
        bar.cell = match CELL_LENGTHS.iter().position(|length| *length == bar.cell) {
            Some(place) => CELL_LENGTHS[(place + 1) % CELL_LENGTHS.len()].to_string(),
            None => CELL_LENGTHS[0].to_string(),
        };
        self.store(app, bar);
    }

    /// The picker of ready bars, opened on the bar as it is.
    fn pick_ready(&mut self, app: &mut App) {
        let bar = self.bar(app);
        self.pick_ready_bar(app, &bar);
    }
}
