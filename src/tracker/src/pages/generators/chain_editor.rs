// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The page that edits a chain, a list of generators that run in order.

use llamatron_model::objects::choices::set_section::SetSection;
use llamatron_model::objects::named::Chain;
use llamatron_model::objects::named_choice::NamedChoice;
use llamatron_model::objects::naming::name_order;
use llamatron_model::schema::tables::generator_registry::GENERATOR_REGISTRY;
use llamatron_names::file_format::{Section, CHAIN_KIND};
use llamatron_names::fill;
use llamatron_strings::{labels, marks, messages, named};

use crate::dialogs::rename::ask_rename;
use crate::dialogs::{ChoiceDialog, Pick};
use crate::document::history::Renames;
use crate::keybindings::{ChainEditor as Keys, KeyClass};
use crate::keys::stepping::Step;
use crate::page_core::app::App;
use crate::page_core::page::{
    editing_caption, follow_name, item_crumb, named_exists, Identity, Named,
};
use crate::pages::generators::generators_page::{
    editor_of, label_of, listed_kinds, new_generator, GeneratorChosen,
};
use crate::pages::list_page::{anywhere, on_item, ListKeyEntry, Listing, Row, SharedKey};
use crate::screen::drawing::Align;
use crate::screen::themes::{self, Color};
use crate::widgets::panels::table::TableColumn;

const COLUMNS: [TableColumn<'static>; 1] = [TableColumn {
    heading: labels::Column::SELECT_ANY_GENERATOR,
    width: None,
    align: Align::Left,
    picks: false,
}];
const FIRST_REPEAT: usize = 2;

pub struct ChainEditor {
    pub name: String,
}

/// Numbers a generator that the chain repeats, from its second step on.
pub fn step_texts(steps: &[(String, String)]) -> Vec<String> {
    let mut seen: Vec<(&(String, String), usize)> = Vec::new();
    let mut shown = Vec::new();
    for step in steps {
        let count = match seen.iter_mut().find(|(found, _)| *found == step) {
            Some((_, count)) => {
                *count += 1;
                *count
            }
            None => {
                seen.push((step, 1));
                1
            }
        };
        let (kind, name) = step;
        shown.push(step_text(
            kind,
            name,
            (count >= FIRST_REPEAT).then_some(count),
        ));
    }
    shown
}

impl ChainEditor {
    fn steps(&self, app: &App) -> Vec<(String, String)> {
        match app.document.setlist().chain(&self.name) {
            Some(chain) => chain.steps().to_vec(),
            _ => Vec::new(),
        }
    }

    fn change_chain(&self, app: &mut App, change: impl FnOnce(&mut Chain)) {
        change_chain(app, &self.name, change);
    }

    fn pick_generator(&self, app: &mut App, title: &str, then: std::rc::Rc<GeneratorChosen>) {
        let setlist = app.document.setlist();
        let mut generators: Vec<(String, String)> = Vec::new();
        for entry in GENERATOR_REGISTRY.iter() {
            for (name, _) in setlist.items(entry.section) {
                generators.push((entry.name.to_string(), name.clone()));
            }
        }
        generators.sort_by_key(|(_, name)| name_order(name));
        let new_generator_choice: Option<(String, String)> = None;
        let mut picks = vec![Pick::of(
            messages::MSG_NEW_GENERATOR_CHOICE,
            new_generator_choice,
        )];
        for (kind, name) in generators {
            let shown = step_text(&kind, &name, None);
            picks.push(Pick::of(&shown, Some((kind, name))));
        }
        let first = 0;
        let dialog = ChoiceDialog::running(
            title,
            picks,
            first,
            move |app: &mut App, picked: &Option<(String, String)>| match picked {
                Some((kind, name)) => then(app, kind, name),
                None => make_generator(app, then.clone()),
            },
        );
        app.show_dialog(Box::new(dialog));
    }
}

fn change_chain(app: &mut App, name: &str, change: impl FnOnce(&mut Chain)) {
    app.document.change_set(|setlist| {
        if let Some(chain) = setlist.chain_mut(name) {
            change(chain);
        }
    });
}

fn step_text(kind: &str, name: &str, count: Option<usize>) -> String {
    let label = label_of(kind);
    match count {
        Some(count) => named(
            marks::MSG_CHAIN_STEP_AGAIN,
            &[
                (fill::NAME, name.into()),
                (fill::NUMBER, count.into()),
                (fill::KIND, label.into()),
            ],
        ),
        None => named(
            marks::MSG_CHAIN_STEP_SHOWN,
            &[(fill::NAME, name.into()), (fill::KIND, label.into())],
        ),
    }
}

fn make_generator(app: &mut App, then: std::rc::Rc<GeneratorChosen>) {
    let kinds = listed_kinds()
        .into_iter()
        .filter(|(kind, _, _)| *kind != CHAIN_KIND)
        .collect();
    new_generator(
        app,
        kinds,
        Box::new(move |app: &mut App, kind: &str, name: &str| {
            then(app, kind, name);
            app.show_page(editor_of(kind, name));
        }),
    );
}

impl Named for ChainEditor {
    fn name(&self) -> &'static str {
        "ChainEditor"
    }

    fn class(&self) -> &'static KeyClass {
        &Keys::CLASS
    }
}

impl Identity for ChainEditor {
    fn follow_renames(&mut self, renames: &Renames) {
        let section = Section::CHAINS;
        follow_name(&mut self.name, section, renames);
    }

    fn still_exists(&self, app: &App) -> bool {
        named_exists(app, Section::CHAINS, &self.name)
    }

    fn crumbs(&self, _app: &App) -> Vec<String> {
        vec![
            labels::Crumb::GENERATORS.to_string(),
            item_crumb(self.name.as_str()),
        ]
    }

    fn caption(&self, _app: &App) -> Option<String> {
        let what = SetSection::Chains.shown_name().to_uppercase();
        Some(editing_caption(&what, self.name.as_str()))
    }

    fn theme(&self) -> Option<Color> {
        Some(themes::GENERATORS)
    }
}

impl Listing for ChainEditor {
    fn columns(&self) -> &[TableColumn<'static>] {
        &COLUMNS
    }

    fn rows(&self, app: &App) -> Vec<Row> {
        let Some(chain) = app.document.setlist().chain(&self.name) else {
            return Vec::new();
        };
        step_texts(chain.steps())
            .into_iter()
            .enumerate()
            .map(|(place, text)| Row::new(place.to_string(), vec![text]))
            .collect()
    }

    fn carries_rows(&self) -> bool {
        true
    }

    fn carry_row(&mut self, app: &mut App, place: usize, step: Step) -> bool {
        let offset = step.offset();
        if !(0..self.steps(app).len() as i64).contains(&(place as i64 + offset)) {
            return false;
        }
        self.change_chain(app, |chain| {
            chain.move_step(place, offset);
        });
        true
    }

    fn key_entries(&self) -> &'static [ListKeyEntry<Self>] {
        KEY_ENTRIES
    }

    fn add_new(&mut self, app: &mut App) -> Option<String> {
        self.add_step(app);
        None
    }

    fn shared_keys(&self, _app: &App, _row: &str) -> &'static [SharedKey] {
        &[SharedKey::Move]
    }
}

impl ChainEditor {
    fn add_step(&mut self, app: &mut App) {
        let chain = self.name.clone();
        let added = std::rc::Rc::new(move |app: &mut App, kind: &str, name: &str| {
            change_chain(app, &chain, |chain| chain.add_step(kind, name));
            let steps = app
                .document
                .setlist()
                .chain(&chain)
                .map_or(0, |chain| chain.steps().len());
            app.cursor_to(&steps.saturating_sub(1).to_string());
        });
        self.pick_generator(app, messages::MSG_ADD_TO_CHAIN_TITLE, added);
    }

    fn change_step(&mut self, app: &mut App, place: usize) {
        let chain = self.name.clone();
        let changed = std::rc::Rc::new(move |app: &mut App, kind: &str, name: &str| {
            change_chain(app, &chain, |chain| chain.set_step(place, kind, name));
        });
        self.pick_generator(app, messages::MSG_CHANGE_STEP_TITLE, changed);
    }
}

static KEY_ENTRIES: &[ListKeyEntry<ChainEditor>] = &[
    ListKeyEntry {
        binding: &Keys::CHANGE,
        when: on_item,
        action: ChainEditor::change,
    },
    ListKeyEntry {
        binding: &Keys::COPY,
        when: on_item,
        action: ChainEditor::copy,
    },
    ListKeyEntry {
        binding: &Keys::REMOVE,
        when: on_item,
        action: ChainEditor::remove,
    },
    ListKeyEntry {
        binding: &Keys::RENAME,
        when: anywhere,
        action: ChainEditor::rename,
    },
];

fn step_index(row: Option<&str>) -> Option<usize> {
    row?.parse().ok()
}

impl ChainEditor {
    fn change(&mut self, app: &mut App, row: Option<&str>) -> Option<String> {
        self.change_step(app, step_index(row)?);
        None
    }

    fn copy(&mut self, app: &mut App, row: Option<&str>) -> Option<String> {
        let place = step_index(row)?;
        self.change_chain(app, |chain| chain.copy_step(place));
        Some((place + 1).to_string())
    }

    fn remove(&mut self, app: &mut App, row: Option<&str>) -> Option<String> {
        let place = step_index(row)?;
        self.change_chain(app, |chain| chain.remove_step(place));
        None
    }

    fn rename(&mut self, app: &mut App, _row: Option<&str>) -> Option<String> {
        let prompt = messages::MSG_RENAME_CHAIN_PROMPT;
        ask_rename(app, Section::CHAINS, &self.name, prompt);
        None
    }
}
