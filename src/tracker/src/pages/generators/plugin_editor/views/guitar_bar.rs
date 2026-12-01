// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A bar of a guitar's strums, shown as the ready-made bar it is, or as its own, and edited in its own editor.

use llamatron_model::file::data::Data;
use llamatron_names::file_format::GuitarifySetting;
use llamatron_names::fill;
use llamatron_strings::{labels, legends, marks, named};

use crate::fields::field::Field;
use crate::pages::generators::generator_home::GeneratorHome;
use crate::pages::generators::guitar_bar_editor::GuitarBarEditor;
use crate::pages::generators::plugin_editor::views::View;
use crate::pages::generators::plugin_editor::writing::data_text;
use crate::pages::generators::plugin_editor::Made;
use crate::pages::one_row_editor::OneRowEditor;
use crate::settings::named_in;
use crate::tables::choices::guitar_bars::{ReadyBar, DEFAULT_READY_BAR, READY_BARS};
use crate::tables::generator_views::GuitarBarView;
use crate::ui::app::App;
use crate::ui::page::Page;

/// A guitar's bar: its strokes, whether each is accented, and how long each of its cells is.
#[derive(PartialEq)]
struct Bar {
    strokes: Vec<String>,
    accents: Vec<bool>,
    cell: String,
}

/// A list of values as texts.
fn texts(items: &[Data]) -> Vec<String> {
    let mut texts = Vec::new();
    for item in items {
        texts.push(data_text(item));
    }
    texts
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

impl Bar {
    /// A ready-made bar.
    fn ready(ready: &ReadyBar) -> Bar {
        let mut strokes = Vec::new();
        for stroke in ready.2 {
            strokes.push(stroke.to_string());
        }
        Bar {
            strokes,
            accents: ready.3.to_vec(),
            cell: ready.1.to_string(),
        }
    }

    /// The bar a generator's settings hold: the default bar's strokes, accents and cell where it writes none.
    fn of(made: &Made<'_>) -> Bar {
        let default = Bar::ready(&DEFAULT_READY_BAR);
        let bar = made.written(GuitarifySetting::BAR);
        let accents = made.written(GuitarifySetting::ACCENTS);
        let strokes = bar.and_then(Data::as_list).map_or(default.strokes, texts);
        let accents = if bar.is_none() && accents.is_none() {
            default.accents
        } else {
            accents_of(accents.and_then(Data::as_list), strokes.len())
        };
        let cell = made.written(GuitarifySetting::CELL);
        Bar {
            strokes,
            accents,
            cell: cell.map_or(default.cell, data_text),
        }
    }

    /// The name of the ready-made bar the bar is, where it is one.
    fn ready_name(&self) -> Option<&'static str> {
        let mut ready_bars = READY_BARS.iter();
        let found = ready_bars.find(|ready| Bar::ready(ready) == *self)?;
        Some(found.0)
    }
}

impl View for GuitarBarView {
    /// The bar by the name of the ready-made bar it is, or as its own, with its cells and their length.
    fn fields(&'static self, made: &mut Made<'_>) -> Vec<Field> {
        let bar = Bar::of(made);
        let name = match bar.ready_name() {
            Some(ready) => named_in(labels::MSG_READY_BAR_NAMES, ready),
            None => labels::MSG_OWN_BAR.to_string(),
        };
        let words = [
            (fill::NAME, name.as_str().into()),
            (fill::COUNT, bar.strokes.len().into()),
            (fill::CELL, bar.cell.as_str().into()),
        ];
        let shown = named(marks::MSG_GUITAR_BAR_SHOWN, &words);
        vec![Field::custom(self.label, &shown).with_enter(legends::What::EDIT)]
    }

    fn editor(
        &self,
        _app: &mut App,
        _kind: &'static str,
        home: GeneratorHome,
    ) -> Option<Box<dyn Page>> {
        Some(Box::new(OneRowEditor::new(GuitarBarEditor { home })))
    }
}
