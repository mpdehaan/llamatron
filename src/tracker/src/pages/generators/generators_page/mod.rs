// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Generators page, which lists the set's generators and chains in the set's order.

use llamatron_model::schema::tables::generator_registry::GENERATOR_REGISTRY;
use llamatron_session::document::list_edits::{generator_kinds, ItemWords, ListedGeneratorKind};
use llamatron_session::document::lists::{ListedRow, GENERATOR_HEADINGS};
use llamatron_session::drawing::Align;
use llamatron_strings::{messages, names};

use crate::dialogs::{PickerDialog, PickerOption};
use crate::fields::field_page::FieldPage;
use crate::keybindings::{GeneratorsPage as Keys, KeyClass};
use crate::page_core::page::{HasKeyClass, Identity, Page};
use crate::pages::generators::chain_editor::ChainEditor;
use crate::pages::generators::generator_editor::GeneratorEditor;
use crate::pages::list_page::{on_item, ListKeyEntry, ListPage, ListPageContent};
use crate::prelude::*;
use crate::screen::themes::{self, Color};
use crate::widgets::panels::table::TableColumn;

const KIND_WIDTH: usize = 12;
const COLUMNS: [TableColumn<'static>; 3] = [
    TableColumn { heading: GENERATOR_HEADINGS[0], width: None, align: Align::Left, picks: false },
    TableColumn {
        heading: GENERATOR_HEADINGS[1],
        width: Some(KIND_WIDTH),
        align: Align::Left,
        picks: false,
    },
    TableColumn {
        heading: GENERATOR_HEADINGS[2],
        width: Some(4),
        align: Align::Right,
        picks: false,
    },
];

pub(crate) fn editor_of(kind: &str, name: &str) -> Box<dyn Page> {
    match GENERATOR_REGISTRY.iter().find(|entry| entry.name == kind) {
        Some(entry) => {
            Box::new(FieldPage::new(GeneratorEditor { kind: entry.name, name: name.to_string() }))
        }
        None => Box::new(ListPage::new(ChainEditor { name: name.to_string() })),
    }
}

pub(crate) type OnGeneratorChosen = dyn Fn(&mut App, &str, &str);

pub(crate) fn new_generator(
    app: &mut App,
    kinds: Vec<ListedGeneratorKind>,
    then: Box<OnGeneratorChosen>,
) {
    let picks = kinds.into_iter().map(|kind| PickerOption::of(kind.label, kind)).collect();
    let dialog = PickerDialog::running(
        messages::MSG_NEW_GENERATOR_KIND_TITLE,
        picks,
        0,
        move |app: &mut App, kind: &ListedGeneratorKind| match app
            .session
            .document
            .add_listed_generator(kind)
        {
            Ok(name) => then(app, kind.kind, &name),
            Err(problem) => app.refuse(&problem),
        },
    );
    app.show_dialog(Box::new(dialog));
}

pub(crate) struct GeneratorsPage;

impl GeneratorsPage {
    fn add(&self, app: &mut App) {
        new_generator(
            app,
            generator_kinds(),
            Box::new(move |app: &mut App, kind: &str, name: &str| {
                app.cursor_to(name);
                app.show_page(editor_of(kind, name));
            }),
        );
    }

    fn open(&mut self, app: &mut App, row: Option<&str>) -> Option<String> {
        let name = row?;
        let generator = app.session.document.generator_kind_of(name)?;
        app.show_page(editor_of(generator.kind, name));
        None
    }
}

static KEY_ENTRIES: &[ListKeyEntry<GeneratorsPage>] =
    &[ListKeyEntry { binding: &Keys::EDIT, when: on_item, action: GeneratorsPage::open }];

impl HasKeyClass for GeneratorsPage {
    fn name(&self) -> &'static str {
        "GeneratorsPage"
    }

    fn class(&self) -> &'static KeyClass {
        &Keys::CLASS
    }
}

impl Identity for GeneratorsPage {
    fn crumbs(&self, _app: &App) -> Vec<String> {
        vec![labels::Crumb::GENERATORS.to_string()]
    }

    fn theme(&self) -> Option<Color> {
        Some(themes::GENERATORS)
    }
}

impl ListPageContent for GeneratorsPage {
    fn columns(&self) -> &[TableColumn<'static>] {
        &COLUMNS
    }

    fn rows(&self, app: &App) -> Vec<ListedRow> {
        app.session.document.generator_rows()
    }

    fn words_of(&self, app: &App, row: &str) -> Option<ItemWords> {
        let generator = app.session.document.generator_kind_of(row)?;
        Some(ItemWords::of(generator.section))
    }

    fn key_entries(&self) -> &'static [ListKeyEntry<Self>] {
        KEY_ENTRIES
    }

    fn add_new(&mut self, app: &mut App) -> Option<String> {
        self.add(app);
        None
    }

    fn row_kind(&self, app: &App, row: &str) -> String {
        let generator = app.session.document.generator_kind_of(row);
        let kind = generator.map_or("", |generator| generator.kind);
        named(names::MSG_GENERATOR_KIND_ROW, &[(fill::KIND, kind.into())])
    }
}

#[cfg(test)]
mod tests;
