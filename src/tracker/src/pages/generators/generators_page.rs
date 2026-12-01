// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Generators page: every generator of the set in one list sorted by name, each with its kind and how often it is used,
//! then + (New). A set's generators and chains share one list of names, so no two rows share a name.

use std::cell::RefCell;
use std::rc::Rc;

use llamatron_model::objects::naming::name_order;
use llamatron_model::schema::tables::file_format::{Section, CHAIN_KIND};
use llamatron_model::schema::tables::plugins::PLUGINS;
use llamatron_names::characters;
use llamatron_names::{fill, spec, words};
use llamatron_strings::names;
use llamatron_strings::{labels, messages, named};

use crate::dialogs::rename::ask_rename;
use crate::dialogs::Answer;
use crate::dialogs::ChoiceDialog;
use crate::dialogs::{ConfirmDialog, OpensOn};
use crate::keybindings::{GeneratorsPage as Keys, KeyClass};
use crate::pages::field_page::FieldPage;
use crate::pages::generators::chain_editor::ChainEditor;
use crate::pages::generators::plugin_editor::PluginEditor;
use crate::pages::list_page::{on_a_thing, ListPage, Listing, Row, RowOffer, MOST_USES_SHOWN};
use crate::ui::app::App;
use crate::ui::drawing::Align;
use crate::ui::page::{Identity, Page};
use crate::ui::themes::{self, Color};
use crate::uses::uses_of;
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

/// A generator plugin's label, the word its pages call it by.
pub fn label_of(kind: &str) -> &'static str {
    use llamatron_strings::plugin_texts::{
        arp, chords, drift, guitarify, hocket, musician, phrasing, shapes, timing,
    };
    match kind {
        words::ARP => arp::MSG_LABEL,
        words::CHORDS => chords::MSG_LABEL,
        spec::DRIFT => drift::MSG_LABEL,
        words::GUITARIFY => guitarify::MSG_LABEL,
        words::HOCKET => hocket::MSG_LABEL,
        words::MUSICIAN => musician::MSG_LABEL,
        words::PHRASING => phrasing::MSG_LABEL,
        words::SHAPES => shapes::MSG_LABEL,
        words::TIMING => timing::MSG_LABEL,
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
        llamatron_strings::legends::MSG_GENERATOR_WHAT,
        &[(fill::LABEL, label.into()), (fill::NAME, name.into())],
    );
    let lines = uses_said(&uses_of(app.document.get_setlist(), section, name));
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
fn uses_said(uses: &[String]) -> Vec<String> {
    let mut lines = Vec::new();
    if uses.is_empty() {
        return lines;
    }
    lines.push(messages::MSG_TAKEN_OUT_OF.to_string());
    lines.extend(uses.iter().take(MOST_USES_SHOWN).cloned());
    if uses.len() > MOST_USES_SHOWN {
        lines.push(named(
            llamatron_strings::errors::ERR_AND_MORE,
            &[(fill::COUNT, (uses.len() - MOST_USES_SHOWN).into())],
        ));
    }
    lines
}

/// Each kind of generator with its section and its label, the chains among them.
pub fn listed_kinds() -> Vec<(&'static str, &'static str, &'static str)> {
    let mut kinds: Vec<(&str, &str, &str)> = PLUGINS
        .iter()
        .map(|plugin| (plugin.name, plugin.section, label_of(plugin.name)))
        .collect();
    kinds.push((CHAIN_KIND, Section::CHAINS, labels::MSG_CHAIN_LABEL));
    kinds.sort_by_key(|(_, _, label)| label.to_lowercase());
    kinds
}

/// The editor of a generator of a kind: a chain's list of steps, or a plugin's settings page.
pub fn editor_of(kind: &str, name: &str) -> Box<dyn Page> {
    match PLUGINS.iter().find(|plugin| plugin.name == kind) {
        Some(plugin) => Box::new(FieldPage::new(PluginEditor {
            kind: plugin.name,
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
    let options = kinds
        .iter()
        .map(|(_, _, label)| label.to_string())
        .collect();
    let mut dialog = ChoiceDialog::new(messages::MSG_NEW_GENERATOR_KIND_TITLE, options, 0);
    dialog.then = Some(Box::new(move |app: &mut App, answer: &Answer| {
        let Answer::Chosen(place) = answer else {
            return;
        };
        let (kind, section, label) = kinds[*place];
        let name = app.document.new_name(section, &suggested_word(label));
        match app.document.add_generator(section, &name) {
            Ok(()) => then(app, kind, &name),
            Err(problem) => app.refuse(&problem),
        }
    }));
    app.show_dialog(Box::new(dialog));
}

/// The Generators page's listing: every generator of the set in one list sorted by name, each with its kind and how
/// often it is used, then + (New).
#[derive(Default)]
pub struct GeneratorsPage {
    /// The generator the cursor goes to when the page is next laid out, such as one a dialog just made or renamed.
    going_to: Rc<RefCell<Option<String>>>,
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
        // Which generator the cursor goes to is known only once the dialog has made it.
        let going_to = self.going_to.clone();
        new_generator(
            app,
            listed_kinds(),
            Box::new(move |app: &mut App, kind: &str, name: &str| {
                *going_to.borrow_mut() = Some(name.to_string());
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
static OFFERS: &[RowOffer<GeneratorsPage>] = &[
    RowOffer {
        binding: &Keys::EDIT,
        on: on_a_thing,
        act: GeneratorsPage::open,
    },
    RowOffer {
        binding: &Keys::RENAME,
        on: on_a_thing,
        act: GeneratorsPage::rename,
    },
    RowOffer {
        binding: &Keys::COPY,
        on: on_a_thing,
        act: GeneratorsPage::copy,
    },
    RowOffer {
        binding: &Keys::DELETE,
        on: on_a_thing,
        act: GeneratorsPage::delete,
    },
];

impl Identity for GeneratorsPage {
    fn name(&self) -> &'static str {
        "GeneratorsPage"
    }

    fn class(&self) -> &'static KeyClass {
        &Keys::CLASS
    }

    fn crumbs(&self, _app: &App) -> Vec<String> {
        vec![labels::Crumb::GENERATORS.to_string()]
    }

    fn theme(&self) -> Option<Color> {
        Some(themes::GENERATORS)
    }

    /// After a rename made here, the cursor goes to the generator under its new name.
    fn follow_renames(&mut self, renames: &crate::history::Renames) {
        if !renames.made_here {
            return;
        }
        let kinds = listed_kinds();
        for (section, _, new) in &renames.named {
            if kinds.iter().any(|(_, found, _)| found == section) {
                *self.going_to.borrow_mut() = Some(new.clone());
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
            rows.push((name, cells));
        }
        rows
    }

    fn offers(&self) -> &'static [RowOffer<Self>] {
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

    fn going_to(&self) -> Option<String> {
        self.going_to.borrow_mut().take()
    }
}

#[cfg(test)]
mod tests {
    use llamatron_model::objects::setlist::Setlist;
    use llamatron_strings::marks;

    use super::*;
    use crate::testing::screen_reader::Screen;
    use crate::ui::app::Tracker;

    /// A set of one song with generators of three kinds, named so that their order by name mixes the kinds.
    const MIXED_KINDS_SET: &str =
        include_str!("../../../../../src/tracker/tests/data/mixed_kinds_set.yml");

    /// The Generators page open on the set of mixed kinds.
    fn mixed_kinds_page() -> Tracker {
        let setlist = Setlist::read_text(MIXED_KINDS_SET).expect("the scenario's set is valid");
        let mut tracker = Tracker::new(crate::document::Document::new(setlist, None));
        tracker
            .app
            .show_page(Box::new(ListPage::new(GeneratorsPage::default())));
        tracker.settle();
        tracker
    }

    /// Every generator is in one list by name, ignoring case, whatever its kind, each row naming its kind, then the + row.
    #[test]
    fn the_page_lists_every_generator_by_name_with_its_kind() {
        let tracker = mixed_kinds_page();
        let screen = Screen::of(&tracker);
        let arpeggiator = label_of(words::ARP);
        let expected = [
            (words::ALPHA, labels::MSG_CHAIN_LABEL),
            ("Bounce", arpeggiator),
            (words::CLIMB, label_of(spec::DRIFT)),
            (words::ZIP, arpeggiator),
        ];
        let mut line_above = None;
        for (name, kind) in expected {
            let row = screen.row_with(name).expect("each generator has a row");
            assert!(
                row.contains(kind),
                "the row of {name} names its kind, {kind}"
            );
            let line = screen.place_of(name).map(|(line, _)| line);
            assert!(
                line > line_above,
                "{name} comes after the generator before it"
            );
            line_above = line;
        }
        let new_row = screen.place_of(marks::MSG_NEW_ROW).map(|(line, _)| line);
        assert!(new_row > line_above, "the + row comes last");
    }
}
