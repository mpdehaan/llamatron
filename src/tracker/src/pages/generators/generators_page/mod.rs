// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Generators page, which lists the set's generators and chains in the set's order.

use llamatron_model::file::constants::file_format::{SetSectionWords, CHAIN_KIND};
use llamatron_model::objects::generators::constants::generators;
use llamatron_model::objects::setlist::uses::uses_of;
use llamatron_model::schema::tables::generator_registry::GENERATOR_REGISTRY;
use llamatron_strings::{legends, messages, names};

use crate::dialogs::{PickerDialog, PickerOption};
use crate::fields::field_page::FieldPage;
use crate::keybindings::{GeneratorsPage as Keys, KeyClass};
use crate::page_core::page::{HasKeyClass, Identity, Page};
use crate::pages::generators::chain_editor::ChainEditor;
use crate::pages::generators::generator_editor::GeneratorEditor;
use crate::pages::list_page::{
    on_item, ItemWords, ListKeyEntry, ListPage, ListPageContent, ListRow,
};
use crate::prelude::*;
use crate::screen::drawing::Align;
use crate::screen::themes::{self, Color};
use crate::widgets::panels::table::TableColumn;

const KIND_WIDTH: usize = 12;
const COLUMNS: [TableColumn<'static>; 3] = [
    TableColumn {
        heading: labels::ColumnHeadings::SELECT_ANY_GENERATOR,
        width: None,
        align: Align::Left,
        picks: false,
    },
    TableColumn {
        heading: labels::ColumnHeadings::KIND,
        width: Some(KIND_WIDTH),
        align: Align::Left,
        picks: false,
    },
    TableColumn {
        heading: labels::ColumnHeadings::USED,
        width: Some(4),
        align: Align::Right,
        picks: false,
    },
];

pub(crate) fn label_of(kind: &str) -> &'static str {
    use llamatron_model::objects::generators::{
        accompaniment, arp, chords, drift, hocket, musician, phrasing, shapes, timing,
    };
    match kind {
        generators::ARP => arp::MSG_LABEL,
        generators::CHORDS => chords::MSG_LABEL,
        generators::DRIFT => drift::MSG_LABEL,
        generators::ACCOMPANIMENT => accompaniment::MSG_LABEL,
        generators::HOCKET => hocket::MSG_LABEL,
        generators::MUSICIAN => musician::MSG_LABEL,
        generators::PHRASING => phrasing::MSG_LABEL,
        generators::SHAPES => shapes::MSG_LABEL,
        generators::TIMING => timing::MSG_LABEL,
        _ => labels::MSG_CHAIN_LABEL,
    }
}

struct ListedGenerator<'g> {
    kind: &'g str,
    name: &'g str,
    section: &'static str,
    label: &'static str,
}

/// Returns each kind with its section and its label.
pub(crate) fn listed_kinds() -> Vec<(&'static str, &'static str, &'static str)> {
    let mut kinds: Vec<(&str, &str, &str)> = GENERATOR_REGISTRY
        .iter()
        .map(|entry| (entry.name, entry.section, label_of(entry.name)))
        .collect();
    kinds.push((CHAIN_KIND, SetSectionWords::CHAINS, labels::MSG_CHAIN_LABEL));
    kinds.sort_by_key(|(_, _, label)| label.to_lowercase());
    kinds
}

pub(crate) fn editor_of(kind: &str, name: &str) -> Box<dyn Page> {
    match GENERATOR_REGISTRY.iter().find(|entry| entry.name == kind) {
        Some(entry) => {
            Box::new(FieldPage::new(GeneratorEditor { kind: entry.name, name: name.to_string() }))
        }
        None => Box::new(ListPage::new(ChainEditor { name: name.to_string() })),
    }
}

fn suggested_word(label: &str) -> String {
    label.trim().to_lowercase().replace(' ', "_")
}

pub(crate) type OnGeneratorChosen = dyn Fn(&mut App, &str, &str);

pub(crate) fn new_generator(
    app: &mut App,
    kinds: Vec<(&'static str, &'static str, &'static str)>,
    then: Box<OnGeneratorChosen>,
) {
    let mut picks = Vec::new();
    for listed in kinds {
        let (_, _, label) = listed;
        picks.push(PickerOption::of(label, listed));
    }
    let dialog = PickerDialog::running(
        messages::MSG_NEW_GENERATOR_KIND_TITLE,
        picks,
        0,
        move |app: &mut App, listed: &(&'static str, &'static str, &'static str)| {
            let (kind, section, label) = *listed;
            let name = app.session.document.new_name(section, &suggested_word(label));
            match app.session.document.add_generator(section, &name) {
                Ok(()) => then(app, kind, &name),
                Err(problem) => app.refuse(&problem),
            }
        },
    );
    app.show_dialog(Box::new(dialog));
}

pub(crate) struct GeneratorsPage;

fn find_generator<'n>(app: &App, name: &'n str) -> Option<ListedGenerator<'n>> {
    let setlist = app.session.document.setlist();
    for (kind, section, label) in listed_kinds() {
        if setlist.items(section).iter().any(|(found, _)| found == name) {
            return Some(ListedGenerator { kind, name, section, label });
        }
    }
    None
}

impl GeneratorsPage {
    fn add(&self, app: &mut App) {
        new_generator(
            app,
            listed_kinds(),
            Box::new(move |app: &mut App, kind: &str, name: &str| {
                app.cursor_to(name);
                app.show_page(editor_of(kind, name));
            }),
        );
    }

    fn open(&mut self, app: &mut App, row: Option<&str>) -> Option<String> {
        let generator = find_generator(app, row?)?;
        app.show_page(editor_of(generator.kind, generator.name));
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

    fn rows(&self, app: &App) -> Vec<ListRow> {
        let setlist = app.session.document.setlist();
        let kinds = listed_kinds();
        let label_of_section = |section: &str| {
            kinds.iter().find(|(_, each, _)| *each == section).map_or("", |(_, _, label)| label)
        };
        let mut rows = Vec::new();
        for (name, section) in setlist.generators_in_order() {
            let uses = uses_of(setlist, section, &name).len();
            let cells = vec![name.clone(), label_of_section(section).to_string(), uses.to_string()];
            rows.push(ListRow::new(name, cells));
        }
        rows
    }

    /// A generator's or a chain's words, which name its kind, in its kind's section.
    fn words_of(&self, app: &App, row: &str) -> Option<ItemWords> {
        let generator = find_generator(app, row)?;
        let label = [(fill::LABEL, generator.label.into())];
        Some(ItemWords {
            section: generator.section,
            rename_prompt: named(messages::MSG_RENAME_GENERATOR_PROMPT, &label),
            what: named(legends::MSG_GENERATOR_WHAT, &label),
        })
    }

    fn key_entries(&self) -> &'static [ListKeyEntry<Self>] {
        KEY_ENTRIES
    }

    fn add_new(&mut self, app: &mut App) -> Option<String> {
        self.add(app);
        None
    }

    fn row_kind(&self, app: &App, row: &str) -> String {
        let kind = find_generator(app, row).map_or("", |generator| generator.kind);
        named(names::MSG_GENERATOR_KIND_ROW, &[(fill::KIND, kind.into())])
    }
}

#[cfg(test)]
mod tests;
