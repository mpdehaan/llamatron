// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Generators page, which lists the set's generators and chains.

use llamatron_model::file::constants::file_format::{SetSectionWords, CHAIN_KIND};
use llamatron_model::objects::generators::constants::generators;
use llamatron_model::objects::naming::name_order;
use llamatron_model::objects::setlist::uses::uses_of;
use llamatron_model::schema::tables::generator_registry::GENERATOR_REGISTRY;
use llamatron_strings::{errors, legends, messages, names};

use crate::dialogs::rename::NameQuestion;
use crate::dialogs::{ConfirmDialog, DefaultAnswer, DialogAnswer, PickerDialog, PickerOption};
use crate::document::history::Renames;
use crate::fields::field_page::FieldPage;
use crate::keybindings::{GeneratorsPage as Keys, KeyClass};
use crate::page_core::page::{HasKeyClass, Identity, Page};
use crate::pages::generators::chain_editor::ChainEditor;
use crate::pages::generators::generator_editor::GeneratorEditor;
use crate::pages::list_page::{
    on_item, ListKeyEntry, ListPage, ListPageContent, ListRow, MAX_LISTED_USES,
};
use crate::prelude::*;
use crate::screen::drawing::Align;
use crate::screen::themes::{self, Color};
use crate::widgets::panels::dialog::TitleKind;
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

pub fn label_of(kind: &str) -> &'static str {
    use llamatron_strings::generator_texts::{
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

fn rename_generator(app: &mut App, generator: &ListedGenerator<'_>) {
    let prompt =
        named(messages::MSG_RENAME_GENERATOR_PROMPT, &[(fill::LABEL, generator.label.into())]);
    NameQuestion::renaming_item(app, generator.section, generator.name, &prompt).ask(app);
}

fn ask_delete_generator(app: &mut App, generator: &ListedGenerator<'_>) {
    let ListedGenerator { name, section, label, .. } = *generator;
    let what = named(
        legends::MSG_GENERATOR_WHAT,
        &[(fill::LABEL, label.into()), (fill::NAME, name.into())],
    );
    let lines = usage_lines(&uses_of(app.document.setlist(), section, name));
    let question = named(messages::MSG_DELETE_QUESTION, &[(fill::WHAT, what.as_str().into())]);
    let name = name.to_string();
    let confirm = ConfirmDialog::new(&question, lines, DefaultAnswer::Yes, TitleKind::Delete).then(
        Box::new(move |app: &mut App, _: &DialogAnswer| {
            if let Err(problem) = app.document.delete_named(section, &name) {
                app.refuse(&problem);
            }
        }),
    );
    app.show_dialog(Box::new(confirm));
}

fn usage_lines(uses: &[String]) -> Vec<String> {
    let mut lines = Vec::new();
    if uses.is_empty() {
        return lines;
    }
    lines.push(messages::MSG_TAKEN_OUT_OF.to_string());
    lines.extend(uses.iter().take(MAX_LISTED_USES).cloned());
    if uses.len() > MAX_LISTED_USES {
        lines.push(named(
            errors::ERR_AND_MORE,
            &[(fill::COUNT, (uses.len() - MAX_LISTED_USES).into())],
        ));
    }
    lines
}

/// Returns each kind with its section and its label.
pub fn listed_kinds() -> Vec<(&'static str, &'static str, &'static str)> {
    let mut kinds: Vec<(&str, &str, &str)> = GENERATOR_REGISTRY
        .iter()
        .map(|entry| (entry.name, entry.section, label_of(entry.name)))
        .collect();
    kinds.push((CHAIN_KIND, SetSectionWords::CHAINS, labels::MSG_CHAIN_LABEL));
    kinds.sort_by_key(|(_, _, label)| label.to_lowercase());
    kinds
}

pub fn editor_of(kind: &str, name: &str) -> Box<dyn Page> {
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

pub type OnGeneratorChosen = dyn Fn(&mut App, &str, &str);

pub fn new_generator(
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
            let name = app.document.new_name(section, &suggested_word(label));
            match app.document.add_generator(section, &name) {
                Ok(()) => then(app, kind, &name),
                Err(problem) => app.refuse(&problem),
            }
        },
    );
    app.show_dialog(Box::new(dialog));
}

#[derive(Default)]
pub struct GeneratorsPage {
    requested_row: Option<String>,
}

fn find_generator<'n>(app: &App, name: &'n str) -> Option<ListedGenerator<'n>> {
    let setlist = app.document.setlist();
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

    fn rename(&mut self, app: &mut App, row: Option<&str>) -> Option<String> {
        let generator = find_generator(app, row?)?;
        rename_generator(app, &generator);
        None
    }

    fn copy(&mut self, app: &mut App, row: Option<&str>) -> Option<String> {
        let generator = find_generator(app, row?)?;
        match app.document.copy_named(generator.section, generator.name) {
            Ok(new) => {
                app.say(&named(messages::MSG_COPIED_TO, &[(fill::NAME, new.as_str().into())]));
                Some(new)
            }
            Err(problem) => {
                app.refuse(&problem);
                None
            }
        }
    }

    fn delete(&mut self, app: &mut App, row: Option<&str>) -> Option<String> {
        let generator = find_generator(app, row?)?;
        ask_delete_generator(app, &generator);
        None
    }
}

static KEY_ENTRIES: &[ListKeyEntry<GeneratorsPage>] = &[
    ListKeyEntry { binding: &Keys::EDIT, when: on_item, action: GeneratorsPage::open },
    ListKeyEntry { binding: &Keys::RENAME, when: on_item, action: GeneratorsPage::rename },
    ListKeyEntry { binding: &Keys::COPY, when: on_item, action: GeneratorsPage::copy },
    ListKeyEntry { binding: &Keys::DELETE, when: on_item, action: GeneratorsPage::delete },
];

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

    fn follow_renames(&mut self, renames: &Renames) {
        if !renames.made_here {
            return;
        }
        let kinds = listed_kinds();
        for (section, _, new) in &renames.named {
            if kinds.iter().any(|(_, found, _)| found == section) {
                self.requested_row = Some(new.clone());
            }
        }
    }
}

impl ListPageContent for GeneratorsPage {
    fn columns(&self) -> &[TableColumn<'static>] {
        &COLUMNS
    }

    fn rows(&self, app: &App) -> Vec<ListRow> {
        let setlist = app.document.setlist();
        let mut generators: Vec<(&str, &str, String)> = Vec::new();
        for (_, section, label) in listed_kinds() {
            for (name, _) in setlist.items(section) {
                generators.push((section, label, name.clone()));
            }
        }
        generators.sort_by_key(|(.., name)| name_order(name));
        let mut rows = Vec::new();
        for (section, label, name) in generators {
            let uses = uses_of(setlist, section, &name).len();
            let cells = vec![name.clone(), label.to_string(), uses.to_string()];
            rows.push(ListRow::new(name, cells));
        }
        rows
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

    fn requested_row(&mut self) -> Option<String> {
        self.requested_row.take()
    }
}

#[cfg(test)]
mod tests;
