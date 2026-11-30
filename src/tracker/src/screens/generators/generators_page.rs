// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Generators page: every generator of the set in one list sorted by name, each with its kind and how often it is used,
//! then + (New). A set's generators and chains share one list of names, so no two rows share a name.

use std::cell::Cell;

use llamatron_model::objects::naming::name_order;
use llamatron_model::schema::tables::file_format::{Section, CHAIN_KIND};
use llamatron_model::schema::tables::limits::MAX_NAME_LENGTH;
use llamatron_model::schema::tables::plugins::PLUGINS;
use llamatron_names::characters;
use llamatron_names::{fill, spec, words};
use llamatron_strings::names;
use llamatron_strings::{labels, marks, messages, named};

use crate::app::App;
use crate::drawing::{Align, Style};
use crate::keybindings::{GeneratorsPage as Keys, KeyClass};
use crate::keys::{in_order, KeyItem};
use crate::page::Page;
use crate::screens::dialogs::completed_from;
use crate::screens::dialogs::Answer;
use crate::screens::dialogs::ChoiceDialog;
use crate::screens::dialogs::{Asks, ConfirmDialog, OpensOn};
use crate::screens::field_page::FieldPage;
use crate::screens::generators::chain_editor::ChainEditor;
use crate::screens::generators::plugin_editor::PluginEditor;
use crate::screens::list_page::ListPage;
use crate::screens::list_page::{column_sizes, row_line, shown_around, ListColumn};
use crate::screens::rename::ask_rename;
use crate::stepping::{arrow_step, stepped_place};
use crate::text::Text;
use crate::themes::{self, Color};
use crate::uses::uses_of;

/// The lines over the list, its headings and the blank line under them.
const HEADING_LINES: usize = 2;

/// The KIND column's width: the longest kind's label and a space.
const KIND_WIDTH: usize = 12;
const COLUMNS: [ListColumn; 3] = [
    ListColumn {
        heading: labels::Column::SELECT_ANY_GENERATOR,
        width: None,
        align: Align::Left,
    },
    ListColumn {
        heading: labels::Column::KIND,
        width: Some(KIND_WIDTH),
        align: Align::Left,
    },
    ListColumn {
        heading: labels::Column::USED,
        width: Some(4),
        align: Align::Right,
    },
];

/// What a row is: a generator, by its kind and name, or + (New).
#[derive(Clone, Debug, PartialEq)]
enum Listed {
    Generator(String, String),
    New,
}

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
    app.show_page(Box::new(confirm));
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

pub struct GeneratorsPage {
    cursor: Cell<usize>,
    /// The generator, by kind and name, that the cursor goes to when the page is next drawn, such as one just renamed.
    going_to: std::rc::Rc<std::cell::RefCell<Option<(String, String)>>>,
    searching: bool,
    typed: String,
    place_before_search: usize,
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
    app.show_page(Box::new(dialog));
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
                *going_to.borrow_mut() = Some((kind.to_string(), name.to_string()));
                app.show_page(editor_of(kind, name));
            }),
        );
    }

    /// Copy a generator, the status line saying what the copy is called and the cursor going to it.
    fn copy_generator(&self, app: &mut App, generator: &ListedGenerator<'_>) {
        match app.document.copy_named(generator.section, generator.name) {
            Ok(new) => {
                app.say(&named(
                    messages::MSG_COPIED_TO,
                    &[(fill::NAME, new.as_str().into())],
                ));
                *self.going_to.borrow_mut() = Some((generator.kind.to_string(), new));
            }
            Err(problem) => app.refuse(&problem),
        }
    }

    pub fn new(app: &App) -> GeneratorsPage {
        let page = GeneratorsPage {
            cursor: Cell::new(0),
            going_to: std::rc::Rc::new(std::cell::RefCell::new(None)),
            searching: false,
            typed: String::new(),
            place_before_search: 0,
        };
        let first = page
            .rows(app)
            .iter()
            .position(|(listed, _)| matches!(listed, Listed::Generator(..)))
            .unwrap_or(0);
        page.cursor.set(first);
        page
    }

    /// Every generator of the set, sorted by name, then the + row.
    fn rows(&self, app: &App) -> Vec<(Listed, Vec<String>)> {
        let setlist = app.document.get_setlist();
        let mut generators: Vec<(&str, &str, &str, String)> = Vec::new();
        for (kind, section, label) in listed_kinds() {
            for (name, _) in setlist.items(section) {
                generators.push((kind, section, label, name.clone()));
            }
        }
        generators.sort_by_key(|(.., name)| name_order(name));
        let mut rows: Vec<(Listed, Vec<String>)> = generators
            .into_iter()
            .map(|(kind, section, label, name)| {
                let uses = uses_of(setlist, section, &name).len();
                let cells = vec![name.clone(), label.to_string(), uses.to_string()];
                (Listed::Generator(kind.to_string(), name), cells)
            })
            .collect();
        rows.push((
            Listed::New,
            vec![marks::MSG_NEW_ROW.to_string(), String::new(), String::new()],
        ));
        rows
    }

    fn place(&self, app: &App) -> usize {
        if let Some((kind, name)) = self.going_to.borrow_mut().take() {
            let wanted = Listed::Generator(kind, name);
            if let Some(found) = self
                .rows(app)
                .iter()
                .position(|(listed, _)| *listed == wanted)
            {
                self.cursor.set(found);
            }
        }
        let place = self.cursor.get().min(self.rows(app).len() - 1);
        self.cursor.set(place);
        place
    }

    fn listed(&self, app: &App) -> Listed {
        let rows = self.rows(app);
        rows[self.place(app)].0.clone()
    }

    /// After a key changed what a search looks for, keep the cursor among the rows it finds, and show what was typed.
    fn settle_search(&self, app: &mut App) {
        let matches = self.matches(app);
        if !matches.is_empty() && !matches.contains(&self.cursor.get()) {
            self.cursor.set(matches[0]);
        }
        app.say(&named(
            messages::MSG_SEARCH_STATUS,
            &[(fill::TEXT, self.typed.as_str().into())],
        ));
    }

    fn matches(&self, app: &App) -> Vec<usize> {
        let rows = self.rows(app);
        if !self.searching {
            return (0..rows.len()).collect();
        }
        let wanted = self.typed.to_lowercase();
        rows.iter()
            .enumerate()
            .filter(|(_, (_, cells))| cells[0].to_lowercase().contains(&wanted))
            .map(|(place, _)| place)
            .collect()
    }

    fn bind(&self, binding: &'static crate::keybindings::Binding) -> KeyItem {
        KeyItem::of(&Keys::CLASS, binding)
    }

    fn search_keys(&self) -> Vec<KeyItem> {
        vec![
            self.bind(&Keys::SEARCH_CANCEL),
            self.bind(&Keys::SELECT).wanting_key(),
            self.bind(&Keys::SEARCH_TYPE).wanting_key(),
            self.bind(&Keys::SEARCH_ERASE),
            self.bind(&Keys::SEARCH_COMPLETE),
            self.bind(&Keys::SEARCH_KEEP),
        ]
    }

    fn move_cursor(&self, app: &mut App, key: &str) {
        let places = self.matches(app);
        if places.is_empty() {
            return;
        }
        let place = self.cursor.get();
        match places.iter().position(|each| *each == place) {
            None => self.cursor.set(places[0]),
            Some(at) => {
                let moved = stepped_place(at, places.len(), arrow_step(key));
                self.cursor.set(places[moved]);
            }
        }
        if self.searching {
            app.say(&named(
                messages::MSG_SEARCH_STATUS,
                &[(fill::TEXT, self.typed.as_str().into())],
            ));
        }
    }

    /// Start a search, every row shown until a letter is typed, the cursor's place kept for ESC.
    fn start_search(&mut self, app: &mut App) {
        self.searching = true;
        self.typed.clear();
        self.place_before_search = self.cursor.get();
        app.say(&named(
            messages::MSG_SEARCH_STATUS,
            &[(fill::TEXT, "".into())],
        ));
    }

    /// End a search, the cursor back where it was.
    fn cancel_search(&mut self, app: &mut App) {
        self.searching = false;
        self.cursor.set(self.place_before_search);
        self.place(app);
    }

    /// End a search, the generator found staying under the cursor once every row shows again.
    fn keep_search(&mut self, app: &mut App) {
        let found = self.listed(app);
        self.searching = false;
        if let Listed::Generator(kind, name) = found {
            *self.going_to.borrow_mut() = Some((kind, name));
            self.place(app);
        }
    }

    /// Complete the search as far as every generator found agrees.
    fn complete_search(&mut self, app: &mut App) {
        let rows = self.rows(app);
        let found: Vec<String> = self
            .matches(app)
            .iter()
            .filter_map(|place| rows.get(*place))
            .map(|(_, cells)| cells[0].trim().to_string())
            .collect();
        self.typed = completed_from(&found, &self.typed);
        self.settle_search(app);
    }

    /// Rename, copy or delete the generator under the cursor, as the key asks.
    fn edit_listed(&mut self, app: &mut App, item: &KeyItem) {
        let Listed::Generator(kind, name) = self.listed(app) else {
            return;
        };
        let Some(&(_, section, label)) = listed_kinds().iter().find(|(found, _, _)| *found == kind)
        else {
            return;
        };
        let generator = ListedGenerator {
            kind: &kind,
            name: &name,
            section,
            label,
        };
        if item.is(&Keys::RENAME) {
            rename_generator(app, &generator);
        } else if item.is(&Keys::COPY) {
            self.copy_generator(app, &generator);
        } else {
            ask_delete_generator(app, &generator);
        }
    }

    /// Open the generator under the cursor on its own page.
    fn open_listed(&self, app: &mut App) {
        if let Listed::Generator(kind, name) = self.listed(app) {
            app.show_page(editor_of(&kind, &name));
        }
    }
}

/// How many of the chains and lists a deleted generator is taken out of its question lists.
const MOST_USES_SHOWN: usize = 5;

impl Page for GeneratorsPage {
    /// The + row, or a generator by its kind, so that each kind's editor is reached.
    fn place_kind(&self, app: &App) -> String {
        // A search offers keys of its own, so a row found by one is a place apart from the same row otherwise.
        if self.searching {
            return words::SEARCHING.to_string();
        }
        match self.listed(app) {
            Listed::Generator(kind, _) => named(
                names::MSG_GENERATOR_KIND_ROW,
                &[(fill::KIND, (kind).into())],
            ),
            Listed::New => words::NEW_ROW_PLACE.to_string(),
        }
    }

    /// After a rename made here, the cursor goes to the generator under its new name.
    fn follow_renames(&mut self, renames: &crate::history::Renames) {
        if !renames.made_here {
            return;
        }
        for (section, _, new) in &renames.named {
            if let Some((kind, _, _)) = listed_kinds()
                .into_iter()
                .find(|(_, found, _)| found == section)
            {
                *self.going_to.borrow_mut() = Some((kind.to_string(), new.clone()));
            }
        }
    }

    fn name(&self) -> &'static str {
        "GeneratorsPage"
    }

    fn class(&self) -> &'static KeyClass {
        &Keys::CLASS
    }

    fn keys(&self, app: &App) -> Vec<KeyItem> {
        let mut keys = vec![
            self.bind(&Keys::BACK),
            self.bind(&Keys::SELECT).wanting_key(),
        ];
        match self.listed(app) {
            Listed::Generator(..) => keys.extend(
                [
                    &Keys::EDIT,
                    &Keys::ADD,
                    &Keys::RENAME,
                    &Keys::COPY,
                    &Keys::DELETE,
                ]
                .into_iter()
                .map(|binding| self.bind(binding)),
            ),
            Listed::New => keys.extend([self.bind(&Keys::ADD_HERE), self.bind(&Keys::ADD)]),
        }
        keys
    }

    fn page_key_table(&self, app: &App) -> Vec<KeyItem> {
        if self.searching {
            return in_order(&Keys::CLASS, self.search_keys());
        }
        let mut table = in_order(&Keys::CLASS, self.keys(app));
        table.push(self.bind(&Keys::SEARCH));
        in_order(&Keys::CLASS, table)
    }

    fn takes_text(&self) -> bool {
        self.searching
    }

    /// A character typed into the search, which keeps the rows holding what was typed.
    fn type_text(&mut self, app: &mut App, character: char) {
        self.typed.push(character);
        self.settle_search(app);
    }

    fn press(&mut self, app: &mut App, item: &KeyItem, key: &str) {
        if item.is(&Keys::BACK) {
            app.go_back();
        } else if item.is(&Keys::SELECT) {
            self.move_cursor(app, key);
        } else if item.is(&Keys::SEARCH) {
            self.start_search(app);
        } else if item.is(&Keys::SEARCH_CANCEL) {
            self.cancel_search(app);
        } else if item.is(&Keys::SEARCH_KEEP) {
            self.keep_search(app);
        } else if item.is(&Keys::SEARCH_ERASE) {
            self.typed.pop();
            self.settle_search(app);
        } else if item.is(&Keys::SEARCH_COMPLETE) {
            self.complete_search(app);
        } else if item.is(&Keys::ADD) || item.is(&Keys::ADD_HERE) {
            self.add(app);
        } else if item.is(&Keys::RENAME) || item.is(&Keys::COPY) || item.is(&Keys::DELETE) {
            self.edit_listed(app, item);
        } else if item.is(&Keys::EDIT) {
            self.open_listed(app);
        }
    }

    fn body(&self, app: &App, width: usize, height: usize) -> Vec<Text> {
        let place = self.place(app);
        let sizes = column_sizes(&COLUMNS, Some(MAX_NAME_LENGTH as usize), width);
        let headings: Vec<String> = COLUMNS
            .iter()
            .map(|column| column.heading.to_string())
            .collect();
        let mut lines = vec![
            row_line(&COLUMNS, &headings, &sizes, Style::BOLD, false),
            Text::default(),
        ];
        let rows = self.rows(app);
        let matches = self.matches(app);
        if matches.is_empty() {
            return lines;
        }
        let at = matches.iter().position(|each| *each == place).unwrap_or(0);
        for index in shown_around(
            matches.len(),
            at,
            height.saturating_sub(HEADING_LINES).max(1),
        ) {
            let row = matches[index];
            let (_, cells) = &rows[row];
            lines.push(row_line(
                &COLUMNS,
                cells,
                &sizes,
                Style::PLAIN,
                row == place,
            ));
        }
        lines
    }

    fn crumbs(&self, _app: &App) -> Vec<String> {
        vec![labels::Crumb::GENERATORS.to_string()]
    }

    fn theme(&self) -> Option<Color> {
        Some(themes::GENERATORS)
    }
}

#[cfg(test)]
mod tests {
    use llamatron_model::objects::setlist::Setlist;

    use super::*;

    /// A set of one song with generators of three kinds, named so that their order by name mixes the kinds.
    const MIXED_KINDS_SET: &str = include_str!("../../../tests/data/mixed_kinds_set.yml");

    fn mixed_kinds_app() -> App {
        let setlist = Setlist::read_text(MIXED_KINDS_SET).expect("the scenario's set is valid");
        App::new(crate::document::Document::new(setlist, None))
    }

    /// Every generator is in one list by name, ignoring case, whatever its kind, each row naming its kind, then the + row.
    #[test]
    fn the_page_lists_every_generator_by_name_with_its_kind() {
        let app = mixed_kinds_app();
        let page = GeneratorsPage::new(&app);
        let rows = page.rows(&app);
        let shown: Vec<(&str, &str)> = rows
            .iter()
            .map(|(_, cells)| (cells[0].as_str(), cells[1].as_str()))
            .collect();
        let arpeggiator = label_of(words::ARP);
        let expected = vec![
            (words::ALPHA, labels::MSG_CHAIN_LABEL),
            ("Bounce", arpeggiator),
            (words::CLIMB, label_of(spec::DRIFT)),
            (words::ZIP, arpeggiator),
            (marks::MSG_NEW_ROW, ""),
        ];
        assert_eq!(shown, expected);
    }
}
