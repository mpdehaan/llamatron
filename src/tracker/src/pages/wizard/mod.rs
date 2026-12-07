// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The song wizard's page, which makes a new song from a few choices and the subgenre's presets. Its tabs are the top
//! of a tree: Genre and Apply hold their fields, and Form, Band and Composition each hold a tree of nodes beside the
//! panel of the node under the cursor. Nothing in the set changes until Apply.

mod apply_tab;
mod band_tab;
mod chords_row;
mod composition_editing;
mod composition_listening;
mod composition_names;
mod composition_panels;
mod composition_tab;
mod double_field;
mod drummer_fields;
mod entry_field;
mod form_tab;
mod genre_tab;
mod marked_choice;
mod names;
mod section_drums_field;
mod song_fields;
mod state;
#[cfg(test)]
mod tests;
mod touch;
mod tree;
mod verse_change_fields;

use std::cell::RefCell;
use std::rc::Rc;

use llamatron_model::schema::tables::limits::MAX_NAME_LENGTH;
use llamatron_names::fill;
use llamatron_strings::legends::KeyName;
use llamatron_strings::{errors, labels, messages, named};

use self::apply_tab::{apply_tab, ApplyView};
use self::band_tab::{band_tab, BandView};
use self::composition_editing::returned_from_editing;
use self::composition_listening::listen_buttons;
use self::composition_panels::CompositionView;
use self::composition_tab::{composition_heard, composition_tab};
use self::form_tab::{form_heard, form_tab, FormView};
use self::genre_tab::{genre_tab, GenreView};
use self::names::section_name;
use self::state::{ChartOf, WizardState};
use crate::dialogs::rename::{ask_new_name, SongRename};
use crate::dialogs::{Answer, ConfirmDialog, MessageDialog, OpensOn};
use crate::fields::field::Field;
use crate::fields::field_page::{FieldPage, Form, FormKeyEntry, FormKeyPress, Node};
use crate::fields::tab_box::{Tab, TabBox};
use crate::keybindings::{KeyClass, WizardPage as Keys};
use crate::keys::shown::KeyItem;
use crate::keys::stepping::Step;
use crate::page_core::app::App;
use crate::page_core::move_mode::say_carried;
use crate::page_core::page::{Identity, Named};
use crate::screen::themes::{self, Color};
use crate::widgets::panels::dialog::TitleKind;

/// The page's state, shared by the page and the fields that change it.
type SharedState = Rc<RefCell<WizardState>>;

/// The song wizard's page: a tab box of Genre, Form, Band, Composition and Apply over the state it keeps.
pub struct SongWizard {
    state: SharedState,
}

impl SongWizard {
    fn starting_in(app: &App) -> SongWizard {
        let state = WizardState::starting_in(app.document.setlist());
        SongWizard {
            state: Rc::new(RefCell::new(state)),
        }
    }

    fn song_name(&self, app: &App) -> String {
        self.state.borrow().song_name(app.document.setlist())
    }

    /// The tab the page has open, by its label.
    fn chosen_tab<'a>(&self, app: &'a App) -> Option<&'a str> {
        app.session.chosen_tabs.get(self.name()).map(String::as_str)
    }
}

/// Opens the song wizard on a new song.
pub fn open_wizard(app: &mut App) {
    let page = FieldPage::new(SongWizard::starting_in(app));
    app.show_page(Box::new(page));
}

impl Named for SongWizard {
    fn name(&self) -> &'static str {
        "SongWizardPage"
    }

    fn class(&self) -> &'static KeyClass {
        &Keys::CLASS
    }
}

impl Identity for SongWizard {
    fn crumbs(&self, _app: &App) -> Vec<String> {
        vec![labels::Crumb::WIZARD.to_string()]
    }

    fn caption(&self, app: &App) -> Option<String> {
        let name = self.song_name(app);
        Some(named(
            labels::MSG_WIZARD_CAPTION,
            &[(fill::NAME, name.as_str().into())],
        ))
    }

    fn theme(&self) -> Option<Color> {
        Some(themes::WIZARD)
    }
}

/// The keys the line under a tab's box says: PgUp for the tab before, where there is one, and PgDn for the tab
/// after.
fn foot_keys(has_before: bool, has_after: bool) -> Vec<KeyItem> {
    let turn = KeyItem::of(&Keys::CLASS, &Keys::TAB_PAGES);
    let mut keys = Vec::new();
    if has_before {
        keys.push(
            turn.clone()
                .named(KeyName::PAGE_UP)
                .saying(labels::MSG_WIZARD_BACK),
        );
    }
    if has_after {
        keys.push(
            turn.named(KeyName::PAGE_DOWN)
                .saying(labels::MSG_WIZARD_NEXT),
        );
    }
    keys
}

/// Each tab with the keys that turn to the tabs beside it said under its box.
fn with_feet(tabs: Vec<Tab>) -> Vec<Tab> {
    let last = tabs.len().saturating_sub(1);
    tabs.into_iter()
        .enumerate()
        .map(|(place, tab)| tab.with_foot(foot_keys(place > 0, place < last)))
        .collect()
}

impl Form for SongWizard {
    fn returned_to(&self, app: &mut App) {
        returned_from_editing(app, &self.state);
    }

    fn form(&self, app: &App) -> Vec<Node> {
        let name = self.song_name(app);
        let (chart, drawn_key, drawn_scale, drawn_composition) = {
            let mut state = self.state.borrow_mut();
            (
                state.chart(ChartOf::Chosen),
                state.chart(ChartOf::DrawnKey),
                state.chart(ChartOf::DrawnScale),
                state.chart(ChartOf::DrawnComposition),
            )
        };
        let genre = GenreView {
            state: &self.state,
            drawn_key: drawn_key.frame,
            drawn_scale: drawn_scale.frame.scale,
            name: &name,
        };
        let form = FormView {
            state: &self.state,
            chart: &chart,
        };
        let band = BandView {
            state: &self.state,
            chart: &chart,
        };
        let composition = CompositionView {
            state: &self.state,
            chart: &chart,
            drawn: &drawn_composition,
        };
        let apply = ApplyView {
            state: &self.state,
            chart: &chart,
            name: &name,
        };
        let tabs = vec![
            genre_tab(&genre),
            form_tab(app, &form),
            band_tab(app, &band),
            composition_tab(app, &composition),
            apply_tab(&apply),
        ];
        let chosen_tab = app.session.chosen_tabs.get(self.name()).cloned();
        let heard = match chosen_tab.as_deref() {
            Some(labels::MSG_WIZARD_FORM_TAB) => form_heard(&form),
            Some(labels::MSG_WIZARD_COMPOSITION_TAB) => composition_heard(app, &composition),
            _ => None,
        };
        let mut nodes = vec![Node::TabBox(TabBox {
            label: labels::MSG_TABS_LABEL.to_string(),
            tabs: with_feet(tabs),
        })];
        let buttons = heard.map(|part| listen_buttons(app, &self.state, part));
        nodes.extend(
            buttons
                .into_iter()
                .flatten()
                .map(|button| Node::Field(Box::new(button))),
        );
        nodes
    }

    /// Asks for the song's name, which the page keeps until Apply.
    fn rename(&self, app: &mut App) -> Option<()> {
        let name = self.song_name(app);
        let taken = app
            .document
            .setlist()
            .song_names()
            .into_iter()
            .map(str::to_string)
            .collect();
        let state = self.state.clone();
        let rename = SongRename {
            prompt: messages::MSG_RENAME_SONG_PROMPT,
            name: &name,
            max_length: MAX_NAME_LENGTH as usize,
            taken,
            store: Box::new(move |_, new| state.borrow_mut().set_name(new)),
        };
        ask_new_name(app, rename);
        Some(())
    }

    fn key_entries(&self) -> &'static [FormKeyEntry<Self>] {
        KEY_ENTRIES
    }

    fn escapes_by_layer(&self) -> bool {
        true
    }

    fn is_carrying(&self) -> bool {
        self.state.borrow().is_carrying()
    }

    fn take_cursor_step(&mut self) -> Option<Step> {
        self.state.borrow_mut().take_cursor_step()
    }
}

/// Whether the cursor is on a node of the Form tab's tree, where the keys of its list of sections work.
fn on_form_tree(page: &SongWizard, app: &App, row: Option<&Field>) -> bool {
    let on_tree = row.is_some_and(Field::is_tree_node);
    on_tree && page.chosen_tab(app) == Some(labels::MSG_WIZARD_FORM_TAB)
}

/// Whether the cursor is on a section of the Form tab's tree.
fn on_section(page: &SongWizard, app: &App, row: Option<&Field>) -> bool {
    on_form_tree(page, app, row) && row.and_then(Field::list_index).is_some()
}

fn is_carrying(page: &SongWizard, _app: &App, _row: Option<&Field>) -> bool {
    page.state.borrow().is_carrying()
}

/// Adds a section at the end of the form, like the section at a place, or like the last, and says so.
fn add_section(app: &mut App, state: &SharedState, like: Option<usize>) {
    let added = state.borrow_mut().add_section(like.unwrap_or(usize::MAX));
    say_about_section(app, state, messages::MSG_WIZARD_SECTION_ADDED, added);
}

/// Says on the status line what was done to the section at a place, by its name.
fn say_about_section(app: &mut App, state: &SharedState, template: &str, place: usize) {
    let chart = state.borrow_mut().chart(ChartOf::Chosen);
    let Some(section) = chart.sections.get(place) else {
        return;
    };
    let name = section_name(&chart.sections, section);
    app.say(&named(template, &[(fill::NAME, name.as_str().into())]));
}

fn add(page: &mut SongWizard, app: &mut App, press: &FormKeyPress<'_>) {
    let like = press.row.and_then(Field::list_index);
    add_section(app, &page.state, like);
}

fn copy(page: &mut SongWizard, app: &mut App, press: &FormKeyPress<'_>) {
    let Some(place) = press.row.and_then(Field::list_index) else {
        return;
    };
    page.state.borrow_mut().copy_section(place);
    say_about_section(
        app,
        &page.state,
        messages::MSG_WIZARD_SECTION_COPIED,
        place + 1,
    );
}

/// Asks before deleting a section, and refuses in a dialog to delete the song's only section.
fn delete(page: &mut SongWizard, app: &mut App, press: &FormKeyPress<'_>) {
    let Some(place) = press.row.and_then(Field::list_index) else {
        return;
    };
    let chart = page.state.borrow_mut().chart(ChartOf::Chosen);
    if chart.sections.len() <= 1 {
        let lines = vec![errors::ERR_WIZARD_LAST_SECTION.to_string()];
        let refusal = MessageDialog::new(errors::ERR_CANT_DELETE_TITLE, lines);
        app.show_dialog(Box::new(refusal));
        return;
    }
    let Some(section) = chart.sections.get(place) else {
        return;
    };
    let name = section_name(&chart.sections, section);
    let what = named(
        messages::MSG_WIZARD_SECTION_WHAT,
        &[(fill::NAME, name.as_str().into())],
    );
    let question = named(
        messages::MSG_DELETE_QUESTION,
        &[(fill::WHAT, what.as_str().into())],
    );
    let state = page.state.clone();
    let confirm = ConfirmDialog::new(&question, Vec::new(), OpensOn::Yes, TitleKind::Delete).then(
        Box::new(move |app: &mut App, _: &Answer| delete_section(app, &state, place, &name)),
    );
    app.show_dialog(Box::new(confirm));
}

fn delete_section(app: &mut App, state: &SharedState, place: usize, name: &str) {
    state.borrow_mut().delete_section(place);
    app.say(&named(
        messages::MSG_WIZARD_SECTION_DELETED,
        &[(fill::NAME, name.into())],
    ));
}

fn pick_up(page: &mut SongWizard, app: &mut App, press: &FormKeyPress<'_>) {
    let (Some(place), Some(row)) = (press.row.and_then(Field::list_index), press.row) else {
        return;
    };
    page.state
        .borrow_mut()
        .pick_up(place, |mode| mode.pick_up(app, row.value()));
}

fn carry(page: &mut SongWizard, app: &mut App, press: &FormKeyPress<'_>) {
    let step = press.item.step_of(press.key);
    let moved = page.state.borrow_mut().carry(step);
    let Some(place) = page.state.borrow().carried().filter(|_| moved) else {
        return;
    };
    let chart = page.state.borrow_mut().chart(ChartOf::Chosen);
    if let Some(section) = chart.sections.get(place) {
        say_carried(app, &section_name(&chart.sections, section));
    }
}

fn put_down(page: &mut SongWizard, _app: &mut App, _press: &FormKeyPress<'_>) {
    page.state.borrow_mut().put_down();
}

static KEY_ENTRIES: &[FormKeyEntry<SongWizard>] = &[
    FormKeyEntry {
        binding: &Keys::CARRY,
        when: is_carrying,
        action: carry,
    },
    FormKeyEntry {
        binding: &Keys::DROP,
        when: is_carrying,
        action: put_down,
    },
    FormKeyEntry {
        binding: &Keys::ADD,
        when: on_form_tree,
        action: add,
    },
    FormKeyEntry {
        binding: &Keys::COPY,
        when: on_section,
        action: copy,
    },
    FormKeyEntry {
        binding: &Keys::DELETE,
        when: on_section,
        action: delete,
    },
    FormKeyEntry {
        binding: &Keys::MOVE,
        when: on_section,
        action: pick_up,
    },
];
