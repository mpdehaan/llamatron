// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Generators page, which lists the set's generators and chains.

use llamatron_model::objects::naming::name_order;
use llamatron_model::schema::tables::generator_registry::GENERATOR_REGISTRY;
use llamatron_names::file_format::{Section, CHAIN_KIND};
use llamatron_names::{characters, fill, generator_names, spec};
use llamatron_strings::{errors, labels, legends, messages, named, names};

use crate::dialogs::rename::ask_rename;
use crate::dialogs::{Answer, ChoiceDialog, ConfirmDialog, OpensOn, Pick};
use crate::document::history::Renames;
use crate::document::uses::uses_of;
use crate::fields::field_page::FieldPage;
use crate::keybindings::{GeneratorsPage as Keys, KeyClass};
use crate::page_core::app::App;
use crate::page_core::page::{Identity, Named, Page};
use crate::pages::generators::chain_editor::ChainEditor;
use crate::pages::generators::generator_editor::GeneratorEditor;
use crate::pages::list_page::{on_item, ListKeyEntry, ListPage, Listing, Row, MAX_LISTED_USES};
use crate::screen::drawing::Align;
use crate::screen::themes::{self, Color};
use crate::widgets::panels::dialog::TitleKind;
use crate::widgets::panels::table::TableColumn;

const KIND_WIDTH: usize = 12;
const COLUMNS: [TableColumn<'static>; 3] = [
    TableColumn {
        heading: labels::Column::SELECT_ANY_GENERATOR,
        width: None,
        align: Align::Left,
        picks: false,
    },
    TableColumn {
        heading: labels::Column::KIND,
        width: Some(KIND_WIDTH),
        align: Align::Left,
        picks: false,
    },
    TableColumn {
        heading: labels::Column::USED,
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
        generator_names::ARP => arp::MSG_LABEL,
        generator_names::CHORDS => chords::MSG_LABEL,
        spec::DRIFT => drift::MSG_LABEL,
        generator_names::ACCOMPANIMENT => accompaniment::MSG_LABEL,
        generator_names::HOCKET => hocket::MSG_LABEL,
        generator_names::MUSICIAN => musician::MSG_LABEL,
        generator_names::PHRASING => phrasing::MSG_LABEL,
        generator_names::SHAPES => shapes::MSG_LABEL,
        generator_names::TIMING => timing::MSG_LABEL,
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
    let prompt = named(
        messages::MSG_RENAME_GENERATOR_PROMPT,
        &[(fill::LABEL, generator.label.into())],
    );
    ask_rename(app, generator.section, generator.name, &prompt);
}

fn ask_delete_generator(app: &mut App, generator: &ListedGenerator<'_>) {
    let ListedGenerator {
        name,
        section,
        label,
        ..
    } = *generator;
    let what = named(
        legends::MSG_GENERATOR_WHAT,
        &[(fill::LABEL, label.into()), (fill::NAME, name.into())],
    );
    let lines = usage_lines(&uses_of(app.document.setlist(), section, name));
    let question = named(
        messages::MSG_DELETE_QUESTION,
        &[(fill::WHAT, what.as_str().into())],
    );
    let name = name.to_string();
    let confirm = ConfirmDialog::new(&question, lines, OpensOn::Yes, TitleKind::Delete).then(
        Box::new(move |app: &mut App, _: &Answer| {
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
    kinds.push((CHAIN_KIND, Section::CHAINS, labels::MSG_CHAIN_LABEL));
    kinds.sort_by_key(|(_, _, label)| label.to_lowercase());
    kinds
}

pub fn editor_of(kind: &str, name: &str) -> Box<dyn Page> {
    match GENERATOR_REGISTRY.iter().find(|entry| entry.name == kind) {
        Some(entry) => Box::new(FieldPage::new(GeneratorEditor {
            kind: entry.name,
            name: name.to_string(),
        })),
        None => Box::new(ListPage::new(ChainEditor {
            name: name.to_string(),
        })),
    }
}

fn suggested_word(label: &str) -> String {
    label.trim().to_lowercase().replace(characters::SPACE, "_")
}

pub type GeneratorChosen = dyn Fn(&mut App, &str, &str);

pub fn new_generator(
    app: &mut App,
    kinds: Vec<(&'static str, &'static str, &'static str)>,
    then: Box<GeneratorChosen>,
) {
    let mut picks = Vec::new();
    for listed in kinds {
        let (_, _, label) = listed;
        picks.push(Pick::of(label, listed));
    }
    let dialog = ChoiceDialog::running(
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
        if setlist
            .items(section)
            .iter()
            .any(|(found, _)| found == name)
        {
            return Some(ListedGenerator {
                kind,
                name,
                section,
                label,
            });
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
                app.say(&named(
                    messages::MSG_COPIED_TO,
                    &[(fill::NAME, new.as_str().into())],
                ));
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
    ListKeyEntry {
        binding: &Keys::EDIT,
        when: on_item,
        action: GeneratorsPage::open,
    },
    ListKeyEntry {
        binding: &Keys::RENAME,
        when: on_item,
        action: GeneratorsPage::rename,
    },
    ListKeyEntry {
        binding: &Keys::COPY,
        when: on_item,
        action: GeneratorsPage::copy,
    },
    ListKeyEntry {
        binding: &Keys::DELETE,
        when: on_item,
        action: GeneratorsPage::delete,
    },
];

impl Named for GeneratorsPage {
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

impl Listing for GeneratorsPage {
    fn columns(&self) -> &[TableColumn<'static>] {
        &COLUMNS
    }

    fn rows(&self, app: &App) -> Vec<Row> {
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
            rows.push(Row::new(name, cells));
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
