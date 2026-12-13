// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Scales page, which lists the set's scales.

use llamatron_model::file::constants::file_format::SetSectionWords;
use llamatron_session::document::lists::{ListedRow, SCALE_HEADINGS};
use llamatron_session::drawing::Align;
use llamatron_strings::{legends, messages, names};

use crate::fields::field_page::FieldPage;
use crate::keybindings::{KeyClass, ScalesPage as Keys};
use crate::page_core::page::{HasKeyClass, Identity};
use crate::pages::list_page::{on_item, ItemWords, ListKeyEntry, ListPageContent};
use crate::pages::set::scale_page::ScalePage;
use crate::prelude::*;
use crate::screen::themes::{self, Color};
use crate::widgets::panels::table::TableColumn;

const COLUMNS: [TableColumn<'static>; 4] = [
    TableColumn { heading: SCALE_HEADINGS[0], width: None, align: Align::Left, picks: false },
    TableColumn { heading: SCALE_HEADINGS[1], width: Some(24), align: Align::Left, picks: false },
    TableColumn { heading: SCALE_HEADINGS[2], width: Some(5), align: Align::Right, picks: false },
    TableColumn { heading: SCALE_HEADINGS[3], width: Some(4), align: Align::Right, picks: false },
];

pub(crate) struct ScalesPage;

impl HasKeyClass for ScalesPage {
    fn name(&self) -> &'static str {
        "ScalesPage"
    }

    fn class(&self) -> &'static KeyClass {
        &Keys::CLASS
    }
}

impl Identity for ScalesPage {
    fn crumbs(&self, _app: &App) -> Vec<String> {
        vec![labels::Crumb::SCALES.to_string()]
    }

    fn theme(&self) -> Option<Color> {
        Some(themes::SCALES)
    }
}

impl ListPageContent for ScalesPage {
    fn columns(&self) -> &[TableColumn<'static>] {
        &COLUMNS
    }

    fn rows(&self, app: &App) -> Vec<ListedRow> {
        app.session.document.scale_rows()
    }

    fn named(&self) -> Option<ItemWords> {
        Some(ItemWords {
            section: SetSectionWords::SCALES,
            rename_prompt: messages::MSG_RENAME_SCALE_PROMPT.to_string(),
            what: legends::MSG_SCALE_WHAT.to_string(),
        })
    }

    fn key_entries(&self) -> &'static [ListKeyEntry<Self>] {
        KEY_ENTRIES
    }

    fn add_new(&mut self, app: &mut App) -> Option<String> {
        add_scale(app)
    }
}

fn add_scale(app: &mut App) -> Option<String> {
    let word = names::MSG_NEW_SCALE_WORD;
    let name = app.session.document.new_name(SetSectionWords::SCALES, word);
    if let Err(problem) = app.session.document.add_scale(&name) {
        app.refuse(&problem);
        return None;
    }
    open_scale(app, &name);
    Some(name)
}

fn open_scale(app: &mut App, name: &str) {
    let page = ScalePage { name: name.to_string() };
    app.show_page(Box::new(FieldPage::new(page)));
}

static KEY_ENTRIES: &[ListKeyEntry<ScalesPage>] =
    &[ListKeyEntry { binding: &Keys::EDIT, when: on_item, action: ScalesPage::edit }];

impl ScalesPage {
    fn edit(&mut self, app: &mut App, row: Option<&str>) -> Option<String> {
        open_scale(app, row?);
        None
    }
}
