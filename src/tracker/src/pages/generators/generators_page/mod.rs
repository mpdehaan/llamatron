// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Generators page: every generator of the set in one list sorted by name, each with its kind and how often it is used,
//! then + (New). A set's generators and chains share one list of names, so no two rows share a name.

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
use crate::pages::list_page::{on_a_thing, ListKeyEntry, ListPage, Listing, Row, MOST_USES_SHOWN};
use crate::screen::drawing::Align;
use crate::screen::themes::{self, Color};
use crate::widgets::panels::dialog::Asks;
use crate::widgets::panels::table::TableColumn;

/// The KIND column's width: the longest kind's label and a space.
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

/// A generator kind's label, the word its pages call it by.
pub fn label_of(kind: &str) -> &'static str {
    use llamatron_strings::generator_texts::{
        arp, chords, drift, guitarify, hocket, musician, phrasing, shapes, timing,
    };
    match kind {
        generator_names::ARP => arp::MSG_LABEL,
        generator_names::CHORDS => chords::MSG_LABEL,
        spec::DRIFT => drift::MSG_LABEL,
        generator_names::GUITARIFY => guitarify::MSG_LABEL,
        generator_names::HOCKET => hocket::MSG_LABEL,
        generator_names::MUSICIAN => musician::MSG_LABEL,
        generator_names::PHRASING => phrasing::MSG_LABEL,
        generator_names::SHAPES => shapes::MSG_LABEL,
        generator_names::TIMING => timing::MSG_LABEL,
        _ => labels::MSG_CHAIN_LABEL,
    }
}

/// A generator the Generators page lists: its kind, its name, and its kind's section and label.
struct ListedGenerator<'g> {
    kind: &'g str,
    name: &'g str,
    section: &'static str,
    label: &'static str,
}

/// Ask for a generator's new name.
fn rename_generator(app: &mut App, generator: &ListedGenerator<'_>) {
    let prompt = named(
        messages::MSG_RENAME_GENERATOR_PROMPT,
        &[(fill::LABEL, generator.label.into())],
    );
    ask_rename(app, generator.section, generator.name, &prompt);
}

/// Ask whether to delete a generator, saying which chains and lists it is taken out of.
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
    let lines = usage_lines(&uses_of(app.document.get_setlist(), section, name));
    let question = named(
        messages::MSG_DELETE_QUESTION,
        &[(fill::WHAT, what.as_str().into())],
    );
    let name = name.to_string();
    let confirm = ConfirmDialog::new(&question, lines, OpensOn::Yes, Asks::ToDelete).then(
        Box::new(move |app: &mut App, _: &Answer| {
            if let Err(problem) = app.document.delete_named(section, &name) {
                app.refuse(&problem);
            }
        }),
    );
    app.show_dialog(Box::new(confirm));
}

/// What a generator is taken out of, as the question to delete it says: up to a few uses, and how many more.
fn usage_lines(uses: &[String]) -> Vec<String> {
    let mut lines = Vec::new();
    if uses.is_empty() {
        return lines;
    }
    lines.push(messages::MSG_TAKEN_OUT_OF.to_string());
    lines.extend(uses.iter().take(MOST_USES_SHOWN).cloned());
    if uses.len() > MOST_USES_SHOWN {
        lines.push(named(
            errors::ERR_AND_MORE,
            &[(fill::COUNT, (uses.len() - MOST_USES_SHOWN).into())],
        ));
    }
    lines
}

/// Each kind of generator with its section and its label, the chains among them.
pub fn listed_kinds() -> Vec<(&'static str, &'static str, &'static str)> {
    let mut kinds: Vec<(&str, &str, &str)> = GENERATOR_REGISTRY
        .iter()
        .map(|entry| (entry.name, entry.section, label_of(entry.name)))
        .collect();
    kinds.push((CHAIN_KIND, Section::CHAINS, labels::MSG_CHAIN_LABEL));
    kinds.sort_by_key(|(_, _, label)| label.to_lowercase());
    kinds
}

/// The editor of a generator of a kind: a chain's list of steps, or a generator kind's settings page.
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

/// A name the tracker makes up from a label: lowercase, an underscore where a space would be.
fn suggested_word(label: &str) -> String {
    label.trim().to_lowercase().replace(characters::SPACE, "_")
}

/// What takes a generator chosen or made, by its kind and name.
pub type GeneratorChosen = dyn Fn(&mut App, &str, &str);

/// Ask which of some kinds of generator to make, each (kind, section, label), make one named after the kind and numbered,
/// and hand its kind and name on.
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

/// The Generators page's listing: every generator of the set in one list sorted by name, each with its kind and how
/// often it is used, then + (New).
#[derive(Default)]
pub struct GeneratorsPage {
    /// The generator the cursor goes to when the page is next laid out, such as one a dialog just made or renamed.
    going_to: Option<String>,
}

/// A generator of the set by its name, with its kind, its section and its kind's label; a set's generators and chains
/// share one list of names, so a name finds one.
fn generator_named<'n>(app: &App, name: &'n str) -> Option<ListedGenerator<'n>> {
    let setlist = app.document.get_setlist();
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
    /// Ask which type of generator to make, make one, put the cursor on it and open it.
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

    /// ENTER: the generator under the cursor opened on its own page.
    fn open(&mut self, app: &mut App, row: Option<&str>) -> Option<String> {
        let generator = generator_named(app, row?)?;
        app.show_page(editor_of(generator.kind, generator.name));
        None
    }

    /// `N`: a prompt for the generator's new name.
    fn rename(&mut self, app: &mut App, row: Option<&str>) -> Option<String> {
        let generator = generator_named(app, row?)?;
        rename_generator(app, &generator);
        None
    }

    /// `C`: the generator copied, the status line saying what the copy is called and the cursor going to it.
    fn copy(&mut self, app: &mut App, row: Option<&str>) -> Option<String> {
        let generator = generator_named(app, row?)?;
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

    /// Bksp: a question whether to delete the generator, saying what it is taken out of.
    fn delete(&mut self, app: &mut App, row: Option<&str>) -> Option<String> {
        let generator = generator_named(app, row?)?;
        ask_delete_generator(app, &generator);
        None
    }
}

/// The Generators page's own keys: ENTER opens a generator, and `N`, `C` and Bksp rename, copy and delete it.
static OFFERS: &[ListKeyEntry<GeneratorsPage>] = &[
    ListKeyEntry {
        binding: &Keys::EDIT,
        when: on_a_thing,
        action: GeneratorsPage::open,
    },
    ListKeyEntry {
        binding: &Keys::RENAME,
        when: on_a_thing,
        action: GeneratorsPage::rename,
    },
    ListKeyEntry {
        binding: &Keys::COPY,
        when: on_a_thing,
        action: GeneratorsPage::copy,
    },
    ListKeyEntry {
        binding: &Keys::DELETE,
        when: on_a_thing,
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

    /// After a rename made here, the cursor goes to the generator under its new name.
    fn follow_renames(&mut self, renames: &Renames) {
        if !renames.made_here {
            return;
        }
        let kinds = listed_kinds();
        for (section, _, new) in &renames.named {
            if kinds.iter().any(|(_, found, _)| found == section) {
                self.going_to = Some(new.clone());
            }
        }
    }
}

impl Listing for GeneratorsPage {
    fn columns(&self) -> &[TableColumn<'static>] {
        &COLUMNS
    }

    /// Every generator of the set, sorted by name.
    fn rows(&self, app: &App) -> Vec<Row> {
        let setlist = app.document.get_setlist();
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
        OFFERS
    }

    fn add_new(&mut self, app: &mut App) -> Option<String> {
        self.add(app);
        None
    }

    /// A generator by its kind, so that each kind's editor is reached.
    fn row_place(&self, app: &App, row: &str) -> String {
        let kind = generator_named(app, row).map_or("", |generator| generator.kind);
        named(names::MSG_GENERATOR_KIND_ROW, &[(fill::KIND, kind.into())])
    }

    fn going_to(&mut self) -> Option<String> {
        self.going_to.take()
    }
}

#[cfg(test)]
mod tests;
