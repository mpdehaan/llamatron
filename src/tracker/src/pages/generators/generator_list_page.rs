// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The page that lists the generators of a track, a scene or a clip, except its built-in ones.

use llamatron_model::file::data::Data;
use llamatron_model::objects::naming::name_order;
use llamatron_model::objects::setlist::Setlist;
use llamatron_model::objects::track_kind::TrackKind;
use llamatron_model::schema::tables::generator_registry::GENERATOR_REGISTRY;
use llamatron_names::file_format::Section;
use llamatron_strings::{errors, labels, messages};

use crate::dialogs::{ChoiceDialog, MessageDialog, Pick};
use crate::document::history::Renames;
use crate::fields::settings_target::GeneratorHolder;
use crate::keybindings::{GeneratorListPage as Keys, KeyClass};
use crate::keys::stepping::Step;
use crate::page_core::app::App;
use crate::page_core::page::{Identity, Named};
use crate::pages::arrange::arrange_tabs::{chain_names, listed_generator, suits};
use crate::pages::generators::generators_page::label_of;
use crate::pages::list_page::{on_item, ListKeyEntry, Listing, Row, SharedKey};
use crate::screen::drawing::Align;
use crate::screen::themes::{self, Color};
use crate::widgets::panels::table::TableColumn;

const COLUMNS: [TableColumn<'static>; 1] = [TableColumn {
    heading: labels::Column::SELECT_ANY_GENERATOR,
    width: None,
    align: Align::Left,
    picks: false,
}];

pub struct GeneratorListPage {
    pub holder: GeneratorHolder,
    pub opener_crumbs: Vec<String>,
}

impl GeneratorListPage {
    fn names(&self, app: &App) -> Vec<String> {
        let song = app.document.song();
        let chains = self.holder.written(song, self.holder.chains_setting());
        chain_names(chains)
    }

    fn store(&self, app: &mut App, names: Vec<String>) {
        let value =
            (!names.is_empty()).then(|| Data::List(names.into_iter().map(Data::Text).collect()));
        self.holder.write(app, self.holder.chains_setting(), value);
    }

    fn add(&self, app: &mut App) {
        ask_to_add(app, self.holder.clone(), true);
    }
}

pub fn ask_to_add(app: &mut App, holder: GeneratorHolder, moves_cursor: bool) {
    {
        let setlist = app.document.setlist();
        let offered = generators_to_add(setlist, holder.track_kind(app.document.song()));
        if offered.is_empty() {
            let lines = vec![errors::ERR_MAKE_A_GENERATOR_FIRST.to_string()];
            app.show_dialog(Box::new(MessageDialog::new(
                errors::ERR_NOTHING_TO_ADD_TITLE,
                lines,
            )));
            return;
        }
        let mut picks = Vec::new();
        for name in offered {
            let shown = listed_generator(setlist, &name);
            picks.push(Pick::of(&shown, name));
        }
        let dialog = ChoiceDialog::running(
            messages::MSG_ADD_GENERATOR_TITLE,
            picks,
            FIRST_CHOICE,
            move |app: &mut App, generator: &String| {
                let page = GeneratorListPage {
                    holder: holder.clone(),
                    opener_crumbs: Vec::new(),
                };
                let mut names = page.names(app);
                names.push(generator.clone());
                let added = (names.len() - 1).to_string();
                page.store(app, names);
                if moves_cursor {
                    app.cursor_to(&added);
                }
            },
        );
        app.show_dialog(Box::new(dialog));
    }
}

const FIRST_CHOICE: usize = 0;

fn generators_to_add(setlist: &Setlist, track: TrackKind) -> Vec<String> {
    let mut found: Vec<(&str, String)> = Vec::new();
    for entry in GENERATOR_REGISTRY.iter() {
        if !suits(entry.name, track) {
            continue;
        }
        for (name, _) in setlist.items(entry.section) {
            found.push((label_of(entry.name), name.clone()));
        }
    }
    for (name, _) in setlist.items(Section::CHAINS) {
        found.push((labels::MSG_CHAIN_LABEL, name.clone()));
    }
    found.sort_by_key(|(label, name)| (name_order(label), name_order(name)));
    found.into_iter().map(|(_, name)| name).collect()
}

impl Named for GeneratorListPage {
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

    fn crumbs(&self, _app: &App) -> Vec<String> {
        let mut crumbs = self.opener_crumbs.clone();
        crumbs.push(labels::Crumb::GENERATORS.to_string());
        crumbs
    }

    fn theme(&self) -> Option<Color> {
        Some(themes::GENERATORS)
    }
}

impl Listing for GeneratorListPage {
    fn columns(&self) -> &[TableColumn<'static>] {
        &COLUMNS
    }

    fn rows(&self, app: &App) -> Vec<Row> {
        let setlist = app.document.setlist();
        self.names(app)
            .iter()
            .enumerate()
            .map(|(place, name)| Row::new(place.to_string(), vec![listed_generator(setlist, name)]))
            .collect()
    }

    fn carries_rows(&self) -> bool {
        true
    }

    fn carry_row(&mut self, app: &mut App, place: usize, step: Step) -> bool {
        let mut names = self.names(app);
        let moved = place as i64 + step.offset();
        if place >= names.len() || !(0..names.len() as i64).contains(&moved) {
            return false;
        }
        names.swap(place, moved as usize);
        self.store(app, names);
        true
    }

    fn key_entries(&self) -> &'static [ListKeyEntry<Self>] {
        KEY_ENTRIES
    }

    fn add_new(&mut self, app: &mut App) -> Option<String> {
        self.add(app);
        None
    }

    fn shared_keys(&self, _app: &App, _row: &str) -> &'static [SharedKey] {
        &[SharedKey::Move]
    }
}

static KEY_ENTRIES: &[ListKeyEntry<GeneratorListPage>] = &[ListKeyEntry {
    binding: &Keys::REMOVE,
    when: on_item,
    action: GeneratorListPage::remove,
}];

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
