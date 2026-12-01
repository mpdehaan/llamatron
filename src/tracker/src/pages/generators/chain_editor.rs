// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A chain's page: its steps in the order they run, each a
//! generator's kind and name, a generator that comes again counted.

use llamatron_model::schema::tables::file_format::{Section, CHAIN_KIND};
use llamatron_model::schema::tables::plugins::PLUGINS;
use llamatron_names::fill;
use llamatron_strings::{labels, marks, messages, named};

use crate::dialogs::rename::ask_rename;
use crate::dialogs::{Answer, ChoiceDialog};
use crate::keybindings::{ChainEditor as Keys, KeyClass};
use crate::pages::generators::generators_page::{
    editor_of, label_of, listed_kinds, new_generator, GeneratorChosen,
};
use crate::pages::list_page::{anywhere, on_a_thing, Listing, Row, RowOffer, SharedKey};
use crate::settings::named_in;
use crate::ui::app::App;
use crate::ui::drawing::Align;
use crate::ui::page::Identity;
use crate::ui::stepping::Step;
use crate::ui::themes::{self, Color};
use crate::widgets::panels::table::TableColumn;

const COLUMNS: [TableColumn<'static>; 1] = [TableColumn {
    heading: labels::Column::SELECT_ANY_GENERATOR,
    width: None,
    align: Align::Left,
    picks: false,
}];
/// The count a generator that comes again in a chain is first shown with.
const FIRST_REPEAT: usize = 2;

pub struct ChainEditor {
    pub name: String,
}

/// A chain's steps as its list shows them, each its kind's name before its own, counted where it comes again.
pub fn steps_shown(steps: &[(String, String)]) -> Vec<String> {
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
        shown.push(step_shown(
            kind,
            name,
            (count >= FIRST_REPEAT).then_some(count),
        ));
    }
    shown
}

/// Where the picker of generators opens: on making a new one.
const NEW_GENERATOR_PLACE: usize = 0;

impl ChainEditor {
    /// The chain's steps, each (kind of generator, its name).
    fn steps(&self, app: &App) -> Vec<(String, String)> {
        match app.document.get_setlist().get_chain(&self.name) {
            Some(chain) => chain.get_steps().to_vec(),
            _ => Vec::new(),
        }
    }

    /// Change the chain, as one edit of the set.
    fn change_chain(
        &self,
        app: &mut App,
        change: impl FnOnce(&mut llamatron_model::objects::named::Chain),
    ) {
        change_chain(app, &self.name, change);
    }

    /// Ask for a generator to run: a new one first, then every generator the set has in one list by name, as the Generators
    /// page lists them; then takes the kind and name of the one chosen, and a new one is made first and its editor opened.
    fn pick_generator(&self, app: &mut App, title: &str, then: std::rc::Rc<GeneratorChosen>) {
        let setlist = app.document.get_setlist();
        let mut offered: Vec<(String, String)> = Vec::new();
        for plugin in PLUGINS.iter() {
            for (name, _) in setlist.items(plugin.section) {
                offered.push((plugin.name.to_string(), name.clone()));
            }
        }
        offered.sort_by_key(|(_, name)| llamatron_model::objects::naming::name_order(name));
        let mut shown = vec![messages::MSG_NEW_GENERATOR_CHOICE.to_string()];
        shown.extend(
            offered
                .iter()
                .map(|(kind, name)| step_shown(kind, name, None)),
        );
        let mut dialog = ChoiceDialog::new(title, shown, NEW_GENERATOR_PLACE);
        dialog.then = Some(Box::new(move |app: &mut App, answer: &Answer| {
            let Answer::Chosen(place) = answer else {
                return;
            };
            if *place == NEW_GENERATOR_PLACE {
                let then = then.clone();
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
                return;
            }
            let (kind, name) = &offered[*place - 1];
            then(app, kind, name);
        }));
        app.show_dialog(Box::new(dialog));
    }
}

/// Change a chain by its name, as one edit of the set.
fn change_chain(
    app: &mut App,
    name: &str,
    change: impl FnOnce(&mut llamatron_model::objects::named::Chain),
) {
    app.document.change_set(|setlist| {
        if let Some(chain) = setlist.get_chain_mut(name) {
            change(chain);
        }
    });
}

/// A step as the chain editor shows it: the generator's kind by its page's name, then its name, counted when count is
/// given.
fn step_shown(kind: &str, name: &str, count: Option<usize>) -> String {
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

impl Identity for ChainEditor {
    fn follow_renames(&mut self, renames: &crate::history::Renames) {
        let section = Section::CHAINS;
        crate::ui::page::follow_name(&mut self.name, section, renames);
    }

    fn still_exists(&self, app: &App) -> bool {
        crate::ui::page::named_exists(app, Section::CHAINS, &self.name)
    }

    fn name(&self) -> &'static str {
        "ChainEditor"
    }

    fn class(&self) -> &'static KeyClass {
        &Keys::CLASS
    }

    fn crumbs(&self, _app: &App) -> Vec<String> {
        vec![
            labels::Crumb::GENERATORS.to_string(),
            named(
                labels::MSG_ITEM_CRUMB,
                &[(fill::NAME, self.name.as_str().into())],
            ),
        ]
    }

    fn caption(&self, _app: &App) -> Option<String> {
        let what = named_in(labels::MSG_CAPTION_WORDS, Section::CHAINS).to_uppercase();
        Some(named(
            labels::MSG_EDITING_CAPTION,
            &[
                (fill::WHAT, what.as_str().into()),
                (fill::NAME, self.name.as_str().into()),
            ],
        ))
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
        let Some(chain) = app.document.get_setlist().get_chain(&self.name) else {
            return Vec::new();
        };
        steps_shown(chain.get_steps())
            .into_iter()
            .enumerate()
            .map(|(place, text)| (place.to_string(), vec![text]))
            .collect()
    }

    fn can_add(&self) -> bool {
        true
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

    fn offers(&self) -> &'static [RowOffer<Self>] {
        OFFERS
    }

    fn add_new(&mut self, app: &mut App) -> Option<String> {
        self.add_step(app);
        None
    }

    /// The chain's steps are moved, though they are not a section's named things.
    fn shared_keys(&self, _app: &App, _row: &str) -> &'static [SharedKey] {
        &[SharedKey::Move]
    }
}

impl ChainEditor {
    /// `A`: a generator picked and added as the chain's last step, the cursor on it.
    fn add_step(&mut self, app: &mut App) {
        let chain = self.name.clone();
        let added = std::rc::Rc::new(move |app: &mut App, kind: &str, name: &str| {
            change_chain(app, &chain, |held| held.add_step(kind, name));
            let steps = app
                .document
                .get_setlist()
                .get_chain(&chain)
                .map_or(0, |held| held.get_steps().len());
            app.cursor_to(&steps.saturating_sub(1).to_string());
        });
        self.pick_generator(app, messages::MSG_ADD_TO_CHAIN_TITLE, added);
    }

    /// ENTER on a step: another generator picked in its place.
    fn change_step(&mut self, app: &mut App, place: usize) {
        let chain = self.name.clone();
        let changed = std::rc::Rc::new(move |app: &mut App, kind: &str, name: &str| {
            change_chain(app, &chain, |held| held.set_step(place, kind, name));
        });
        self.pick_generator(app, messages::MSG_CHANGE_STEP_TITLE, changed);
    }
}

/// The chain editor's own keys: ENTER changes the step under the cursor, `C` copies it, Bksp removes it, and `N` renames
/// the chain wherever the cursor is.
static OFFERS: &[RowOffer<ChainEditor>] = &[
    RowOffer {
        binding: &Keys::CHANGE,
        on: on_a_thing,
        act: ChainEditor::change,
    },
    RowOffer {
        binding: &Keys::COPY,
        on: on_a_thing,
        act: ChainEditor::copy,
    },
    RowOffer {
        binding: &Keys::REMOVE,
        on: on_a_thing,
        act: ChainEditor::remove,
    },
    RowOffer {
        binding: &Keys::RENAME,
        on: anywhere,
        act: ChainEditor::rename,
    },
];

/// The place in the chain of a step's row.
fn step_place(row: Option<&str>) -> Option<usize> {
    row?.parse().ok()
}

impl ChainEditor {
    /// ENTER: the step under the cursor changed to another generator.
    fn change(&mut self, app: &mut App, row: Option<&str>) -> Option<String> {
        self.change_step(app, step_place(row)?);
        None
    }

    /// `C`: the step under the cursor copied after itself, the cursor going to the copy.
    fn copy(&mut self, app: &mut App, row: Option<&str>) -> Option<String> {
        let place = step_place(row)?;
        self.change_chain(app, |chain| chain.copy_step(place));
        Some((place + 1).to_string())
    }

    /// Bksp: the step under the cursor removed.
    fn remove(&mut self, app: &mut App, row: Option<&str>) -> Option<String> {
        let place = step_place(row)?;
        self.change_chain(app, |chain| chain.remove_step(place));
        None
    }

    /// `N`: a prompt for the chain's new name.
    fn rename(&mut self, app: &mut App, _row: Option<&str>) -> Option<String> {
        let prompt = messages::MSG_RENAME_CHAIN_PROMPT;
        ask_rename(app, Section::CHAINS, &self.name, prompt);
        None
    }
}
