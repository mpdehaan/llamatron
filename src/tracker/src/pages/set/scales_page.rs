// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Scales page, which lists the set's scales.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_model::file::constants::file_format::SetSectionWords;
use llamatron_model::objects::named::{KIND, ROOT};
use llamatron_model::objects::setlist::uses::uses_of;
use llamatron_model::objects::setlist::Item;
use llamatron_model::objects::song;
use llamatron_session::drawing::Align;
use llamatron_strings::{legends, messages, names, shown};

use crate::fields::field_page::FieldPage;
use crate::keybindings::{KeyClass, ScalesPage as Keys};
use crate::page_core::page::{HasKeyClass, Identity};
use crate::pages::list_page::{on_item, ItemWords, ListKeyEntry, ListPageContent, ListRow};
use crate::pages::set::scale_page::{scale_kind_name, ScalePage};
use crate::prelude::*;
use crate::screen::themes::{self, Color};
use crate::widgets::panels::table::TableColumn;

const COLUMNS: [TableColumn<'static>; 4] = [
    TableColumn {
        heading: labels::ColumnHeadings::SELECT_SCALE,
        width: None,
        align: Align::Left,
        picks: false,
    },
    TableColumn {
        heading: labels::ColumnHeadings::SCALE,
        width: Some(24),
        align: Align::Left,
        picks: false,
    },
    TableColumn {
        heading: labels::ColumnHeadings::NOTES,
        width: Some(5),
        align: Align::Right,
        picks: false,
    },
    TableColumn {
        heading: labels::ColumnHeadings::USED,
        width: Some(4),
        align: Align::Right,
        picks: false,
    },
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

    fn rows(&self, app: &App) -> Vec<ListRow> {
        let setlist = app.session.document.setlist();
        let song_scale = app.session.document.song().own(&song::SCALE);
        let mut rows = Vec::new();
        for (name, item) in setlist.items(SetSectionWords::SCALES) {
            let Item::Scale(scale) = item else { continue };
            let mark = if song_scale.as_deref() == Some(name.as_str()) {
                marks::MSG_SONG_SCALE_MARK
            } else {
                ""
            };
            let (root, kind) = (scale.get(&ROOT), scale.get(&KIND));
            let notes = shown::scale_root_and_kind(&root, &kind);
            let size = scale_kind_name(&kind).map_or(0, |kind| kind.shape().len());
            let uses = uses_of(setlist, SetSectionWords::SCALES, name).len();
            rows.push(ListRow::new(
                name.clone(),
                vec![format!("{name}{mark}"), notes, size.to_string(), uses.to_string()],
            ));
        }
        rows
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
