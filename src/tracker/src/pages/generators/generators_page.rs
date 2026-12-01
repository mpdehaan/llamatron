// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Generators page: every generator of the set in one list sorted by name, each with its kind and how often it is used,
//! then + (New). A set's generators and chains share one list of names, so no two rows share a name.

use llamatron_model::objects::naming::name_order;
use llamatron_model::schema::tables::file_format::{Section, CHAIN_KIND};
use llamatron_model::schema::tables::limits::MAX_NAME_LENGTH;
use llamatron_model::schema::tables::plugins::PLUGINS;
use llamatron_names::characters;
use llamatron_names::{fill, spec, words};
use llamatron_strings::names;
use llamatron_strings::{labels, marks, messages, named};

use crate::dialogs::rename::ask_rename;
use crate::dialogs::Answer;
use crate::dialogs::ChoiceDialog;
use crate::dialogs::{ConfirmDialog, OpensOn};
use crate::keybindings::{GeneratorsPage as Keys, KeyClass};
use crate::pages::field_page::FieldPage;
use crate::pages::generators::chain_editor::ChainEditor;
use crate::pages::generators::plugin_editor::PluginEditor;
use crate::pages::list_page::ListPage;
use crate::pages::list_page::HEADING_LINES;
use crate::pages::list_page::MOST_USES_SHOWN;
use crate::ui::app::App;
use crate::ui::drawing::{Align, Style};
use crate::ui::keys::{in_order, KeyItem};
use crate::ui::page::{Drawn, Keyed, Page};
use crate::ui::text::Text;
use crate::ui::themes::{self, Color};
use crate::uses::uses_of;
use crate::widgets::controls::list_cursor::{ListCursor, ListRows};
use crate::widgets::geometry::Size;
use crate::widgets::map::Map;
use crate::widgets::panels::dialog::Asks;
use crate::widgets::panels::list::{ListColumn, ListTable};
use crate::widgets::viewport::Window;
use crate::widgets::Pressed;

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

pub struct GeneratorsPage {
    /// The row the cursor is on, and the search.
    list: ListCursor,
    /// The generator, by kind and name, that the cursor goes to when the page is next drawn, such as one just renamed.
    going_to: std::rc::Rc<std::cell::RefCell<Option<(String, String)>>>,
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

impl GeneratorsPage {
    /// The + row, or a generator by its kind, so that each kind's editor is reached.
    fn cursor_place(&self, app: &App) -> String {
        // A search offers keys of its own, so a row found by one is a place apart from the same row otherwise.
        if self.list.is_searching() {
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
        let mut page = GeneratorsPage {
            list: ListCursor::default(),
            going_to: std::rc::Rc::new(std::cell::RefCell::new(None)),
        };
        let first = page
            .rows(app)
            .iter()
            .position(|(listed, _)| matches!(listed, Listed::Generator(..)))
            .unwrap_or(0);
        page.list.set_place(first);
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

    fn place(&self, _app: &App) -> usize {
        self.list.place()
    }

    /// The cursor put on the generator a dialog's answer asked for, then kept on the list as rows go.
    fn settle_place(&mut self, app: &App) {
        let rows = self.rows(app);
        if let Some((kind, name)) = self.going_to.borrow_mut().take() {
            let wanted = Listed::Generator(kind, name);
            if let Some(found) = rows.iter().position(|(listed, _)| *listed == wanted) {
                self.list.set_place(found);
            }
        }
        self.list.kept_within(rows.len());
    }

    fn listed(&self, app: &App) -> Listed {
        let rows = self.rows(app);
        rows[self.place(app)].0.clone()
    }

    /// The rows by their names, as the list's cursor and its search read them.
    fn named_rows(&self, app: &App) -> Vec<String> {
        self.rows(app)
            .into_iter()
            .map(|(_, cells)| cells.into_iter().next().unwrap_or_default())
            .collect()
    }

    fn matches(&self, app: &App) -> Vec<usize> {
        let names = self.named_rows(app);
        self.list.matches(ListRows {
            names: &names,
            count: names.len(),
        })
    }

    /// Say on the status line what the search has typed, while searching.
    fn show_search(&self, app: &mut App) {
        if self.list.is_searching() {
            app.say(&named(
                messages::MSG_SEARCH_STATUS,
                &[(fill::TEXT, self.list.typed().into())],
            ));
        }
    }

    /// A key the list's cursor answers alike on every list, its search's among them; whether it was one.
    fn press_list(&mut self, app: &mut App, item: &KeyItem, key: &str) -> bool {
        let names = self.named_rows(app);
        let rows = ListRows {
            names: &names,
            count: names.len(),
        };
        if matches!(self.list.press(item, key, rows), Pressed::Passed) {
            return false;
        }
        self.settle_place(app);
        self.show_search(app);
        true
    }

    fn bind(&self, binding: &'static crate::keybindings::Binding) -> KeyItem {
        KeyItem::of(&Keys::CLASS, binding)
    }

    /// End a search, the generator found staying under the cursor once every row shows again.
    fn keep_search(&mut self, app: &mut App, item: &KeyItem, key: &str) {
        let found = self.listed(app);
        self.press_list(app, item, key);
        if let Listed::Generator(kind, name) = found {
            *self.going_to.borrow_mut() = Some((kind, name));
            self.settle_place(app);
        }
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

impl Keyed for GeneratorsPage {
    fn lay_out(&mut self, app: &App, _screen: Size) {
        self.settle_place(app);
    }

    fn name(&self) -> &'static str {
        "GeneratorsPage"
    }

    fn class(&self) -> &'static KeyClass {
        &Keys::CLASS
    }

    fn keys(&self, app: &App) -> Vec<KeyItem> {
        let mut keys = vec![self.bind(&Keys::BACK), self.bind(&Keys::SELECT)];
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
        if self.list.is_searching() {
            return in_order(&Keys::CLASS, self.list.keys(&Keys::CLASS));
        }
        let mut table = in_order(&Keys::CLASS, self.keys(app));
        table.push(self.bind(&Keys::SEARCH));
        in_order(&Keys::CLASS, table)
    }

    fn takes_text(&self) -> bool {
        self.list.is_searching()
    }

    /// A character typed into the search, which keeps the rows holding what was typed.
    fn type_text(&mut self, app: &mut App, character: char) {
        let names = self.named_rows(app);
        let rows = ListRows {
            names: &names,
            count: names.len(),
        };
        self.list.type_character(character, rows);
        self.show_search(app);
    }

    fn press(&mut self, app: &mut App, item: &KeyItem, key: &str) {
        if item.is(&Keys::BACK) {
            app.go_back();
        } else if item.is(&Keys::SEARCH_KEEP) {
            self.keep_search(app, item, key);
        } else if self.press_list(app, item, key) {
        } else if item.is(&Keys::ADD) || item.is(&Keys::ADD_HERE) {
            self.add(app);
        } else if item.is(&Keys::RENAME) || item.is(&Keys::COPY) || item.is(&Keys::DELETE) {
            self.edit_listed(app, item);
        } else if item.is(&Keys::EDIT) {
            self.open_listed(app);
        }
    }
}

impl GeneratorsPage {
    /// The lines between the header and the status line.
    fn body_lines(&self, app: &App, width: usize, height: usize) -> Vec<Text> {
        let place = self.place(app);
        let table = ListTable::across(&COLUMNS, Some(MAX_NAME_LENGTH as usize), width);
        let mut lines = table.heading_lines();
        let rows = self.rows(app);
        let matches = self.matches(app);
        if matches.is_empty() {
            return lines;
        }
        let at = matches.iter().position(|each| *each == place).unwrap_or(0);
        for index in Window::centered_on(
            matches.len(),
            at,
            height.saturating_sub(HEADING_LINES).max(1),
        ) {
            let row = matches[index];
            let (_, cells) = &rows[row];
            let selected = row == place;
            lines.push(table.row(cells, Style::PLAIN, selected));
        }
        lines
    }
}

impl Page for GeneratorsPage {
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

    /// The body's lines; the page reports nothing it drew, so the map is empty.
    fn drawn(&self, app: &App, width: usize, height: usize) -> Drawn {
        let mut map = Map::default();
        map.mark_place(&self.cursor_place(app));
        Drawn {
            lines: self.body_lines(app, width, height),
            map,
        }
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
    const MIXED_KINDS_SET: &str =
        include_str!("../../../../../src/tracker/tests/data/mixed_kinds_set.yml");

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
