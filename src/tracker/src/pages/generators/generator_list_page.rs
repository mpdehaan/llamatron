// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The page that lists the generators of a track, a scene or a clip, except its built-in ones.

use llamatron_core::data::Data;
use llamatron_core::editing::listing::move_in_list;
use llamatron_model::file::constants::file_format::SetSectionWords;
use llamatron_model::objects::naming::name_order;
use llamatron_model::objects::setlist::Setlist;
use llamatron_model::objects::track_type::TrackType;
use llamatron_model::schema::tables::generator_registry::{listed_generator, GENERATOR_REGISTRY};
use llamatron_session::document::addresses::GeneratorOwner;
use llamatron_session::document::history::Renames;
use llamatron_session::document::list_edits::generator_label;
use llamatron_session::document::lists::ListedRow;
use llamatron_session::drawing::Align;
use llamatron_strings::{errors, messages};

use crate::dialogs::{MessageDialog, PickerDialog, PickerOption};
use crate::fields::settings_target::{owner_crumbs, set_chains};
use crate::keybindings::{GeneratorListPage as Keys, KeyClass};
use crate::keys::stepping::StepWay;
use crate::page_core::page::{HasKeyClass, Identity};
use crate::pages::arrange::arrange_tabs::chain_names;
use crate::pages::list_page::{on_item, ListKeyEntry, ListPageContent, RowSource};
use crate::prelude::*;
use crate::screen::themes::{self, Color};
use crate::widgets::panels::table::TableColumn;

const COLUMNS: [TableColumn<'static>; 1] = [TableColumn {
    heading: labels::ColumnHeadings::SELECT_ANY_GENERATOR,
    width: None,
    align: Align::Left,
    picks: false,
}];

pub(crate) struct GeneratorListPage {
    pub(crate) holder: GeneratorOwner,
}

impl GeneratorListPage {
    fn names(&self, app: &App) -> Vec<String> {
        let chains = self.holder.chains(&app.session.document);
        chain_names(chains.as_ref())
    }

    fn store(&self, app: &mut App, names: Vec<String>) {
        let value =
            (!names.is_empty()).then(|| Data::List(names.into_iter().map(Data::Text).collect()));
        set_chains(&self.holder, app, value);
    }

    fn add(&self, app: &mut App) {
        ask_to_add(app, self.holder.clone(), AfterAdding::CursorToNew);
    }
}

/// Where the cursor goes once a chain is added: onto it, on the holder's list of chains, or where it was, on a page that
/// lists the chains among other things.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum AfterAdding {
    CursorToNew,
    CursorStays,
}

pub(crate) fn ask_to_add(app: &mut App, holder: GeneratorOwner, after: AfterAdding) {
    {
        let setlist = app.session.document.setlist();
        let offered = generators_to_add(setlist, holder.track_kind(app.session.document.song()));
        if offered.is_empty() {
            let lines = vec![errors::ERR_MAKE_A_GENERATOR_FIRST.to_string()];
            app.show_dialog(Box::new(MessageDialog::new(errors::ERR_NOTHING_TO_ADD_TITLE, lines)));
            return;
        }
        let mut picks = Vec::new();
        for name in offered {
            let shown = listed_generator(setlist, &name);
            picks.push(PickerOption::of(&shown, name));
        }
        let dialog = PickerDialog::running(
            messages::MSG_ADD_GENERATOR_TITLE,
            picks,
            FIRST_CHOICE,
            move |app: &mut App, generator: &String| {
                let page = GeneratorListPage { holder: holder.clone() };
                let mut names = page.names(app);
                names.push(generator.clone());
                let added = (names.len() - 1).to_string();
                page.store(app, names);
                if after == AfterAdding::CursorToNew {
                    app.cursor_to(&added);
                }
            },
        );
        app.show_dialog(Box::new(dialog));
    }
}

const FIRST_CHOICE: usize = 0;

fn generators_to_add(setlist: &Setlist, track: TrackType) -> Vec<String> {
    let mut found: Vec<(&str, String)> = Vec::new();
    for entry in GENERATOR_REGISTRY.iter() {
        if !track.suits(entry.name) {
            continue;
        }
        for (name, _) in setlist.items(entry.section) {
            found.push((generator_label(entry.name), name.clone()));
        }
    }
    for (name, _) in setlist.items(SetSectionWords::CHAINS) {
        found.push((labels::MSG_CHAIN_LABEL, name.clone()));
    }
    found.sort_by_key(|(label, name)| (name_order(label), name_order(name)));
    found.into_iter().map(|(_, name)| name).collect()
}

impl HasKeyClass for GeneratorListPage {
    fn name(&self) -> &'static str {
        "GeneratorListPage"
    }

    fn class(&self) -> &'static KeyClass {
        &Keys::CLASS
    }
}

impl Identity for GeneratorListPage {
    fn follow_renames(&mut self, renames: &Renames) {
        self.holder.follow_renames(renames);
    }

    fn crumbs(&self, app: &App) -> Vec<String> {
        let mut crumbs = owner_crumbs(&self.holder, app);
        crumbs.push(labels::Crumb::GENERATORS.to_string());
        crumbs
    }

    fn theme(&self) -> Option<Color> {
        Some(themes::GENERATORS)
    }
}

impl ListPageContent for GeneratorListPage {
    fn columns(&self) -> &[TableColumn<'static>] {
        &COLUMNS
    }

    fn rows(&self, app: &App) -> Vec<ListedRow> {
        let setlist = app.session.document.setlist();
        self.names(app)
            .iter()
            .enumerate()
            .map(|(place, name)| {
                ListedRow::new(place.to_string(), vec![listed_generator(setlist, name)])
            })
            .collect()
    }

    fn row_source(&self) -> RowSource {
        RowSource::Places
    }

    fn carry_row(&mut self, app: &mut App, place: usize, step: StepWay) -> bool {
        let mut names = self.names(app);
        let moved = move_in_list(&mut names, place, step.offset());
        if moved {
            self.store(app, names);
        }
        moved
    }

    fn key_entries(&self) -> &'static [ListKeyEntry<Self>] {
        KEY_ENTRIES
    }

    fn add_new(&mut self, app: &mut App) -> Option<String> {
        self.add(app);
        None
    }
}

static KEY_ENTRIES: &[ListKeyEntry<GeneratorListPage>] =
    &[ListKeyEntry { binding: &Keys::REMOVE, when: on_item, action: GeneratorListPage::remove }];

impl GeneratorListPage {
    fn remove(&mut self, app: &mut App, row: Option<&str>) -> Option<String> {
        let place: usize = row?.parse().ok()?;
        let mut names = self.names(app);
        if place < names.len() {
            names.remove(place);
            self.store(app, names);
        }
        None
    }
}
