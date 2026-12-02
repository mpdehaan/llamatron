// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Scales page: the set's scales, each with its notes,
//! its size and how much uses it, the song's own marked; ENTER opens a scale's page.

use llamatron_model::objects::setlist::Item;
use llamatron_names::file_format::Section;
use llamatron_strings::{labels, legends, marks, messages, names, shown};

use crate::document::uses::uses_of;
use crate::fields::field_page::FieldPage;
use crate::keybindings::{KeyClass, ScalesPage as Keys};
use crate::page_core::app::App;
use crate::page_core::page::{Identity, Named};
use crate::pages::list_page::{on_a_thing, ListKeyEntry, Listing, NamedWords, Row};
use crate::pages::set::scale_page::{scale_kind_name, ScalePage};
use crate::screen::drawing::Align;
use crate::screen::themes::{self, Color};
use crate::widgets::panels::table::TableColumn;

const COLUMNS: [TableColumn<'static>; 4] = [
    TableColumn {
        heading: labels::Column::SELECT_SCALE,
        width: None,
        align: Align::Left,
        picks: false,
    },
    TableColumn {
        heading: labels::Column::SCALE,
        width: Some(24),
        align: Align::Left,
        picks: false,
    },
    TableColumn {
        heading: labels::Column::NOTES,
        width: Some(5),
        align: Align::Right,
        picks: false,
    },
    TableColumn {
        heading: labels::Column::USED,
        width: Some(4),
        align: Align::Right,
        picks: false,
    },
];

pub struct ScalesPage;

impl Named for ScalesPage {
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

impl Listing for ScalesPage {
    fn columns(&self) -> &[TableColumn<'static>] {
        &COLUMNS
    }

    fn rows(&self, app: &App) -> Vec<Row> {
        let setlist = app.document.get_setlist();
        let song_scale = app.document.song().get_scale_name();
        let mut rows = Vec::new();
        for (name, item) in setlist.items(Section::SCALES) {
            let Item::Scale(scale) = item else { continue };
            let mark = if song_scale.as_deref() == Some(name.as_str()) {
                marks::MSG_SONG_SCALE_MARK
            } else {
                ""
            };
            let root = scale.get_root().as_str().unwrap_or("").to_string();
            let kind = scale.get_kind().as_str().unwrap_or("").to_string();
            let notes = shown::scale_root_and_kind(&root, &kind);
            let size = scale_kind_name(&kind).map_or(0, |kind| kind.get_shape().len());
            let uses = uses_of(setlist, Section::SCALES, name).len();
            rows.push(Row::new(
                name.clone(),
                vec![
                    format!("{name}{mark}"),
                    notes,
                    size.to_string(),
                    uses.to_string(),
                ],
            ));
        }
        rows
    }

    fn named(&self) -> Option<NamedWords> {
        Some(NamedWords {
            section: Section::SCALES,
            rename_prompt: messages::MSG_RENAME_SCALE_PROMPT,
            what: legends::MSG_SCALE_WHAT,
        })
    }

    fn key_entries(&self) -> &'static [ListKeyEntry<Self>] {
        OFFERS
    }

    fn add_new(&mut self, app: &mut App) -> Option<String> {
        add_scale(app)
    }
}

/// A new scale, C major, named by its number as every new thing is, opened on its page to be changed; its name, or None
/// where the set refused it.
fn add_scale(app: &mut App) -> Option<String> {
    let word = names::MSG_NEW_SCALE_WORD;
    let name = app.document.new_name(Section::SCALES, word);
    if let Err(problem) = app.document.add_scale(&name) {
        app.refuse(&problem);
        return None;
    }
    open_scale(app, &name);
    Some(name)
}

/// Open a scale's page.
fn open_scale(app: &mut App, name: &str) {
    let page = ScalePage {
        name: name.to_string(),
    };
    app.show_page(Box::new(FieldPage::new(page)));
}

/// The Scales page's own key: ENTER opens the scale under the cursor.
static OFFERS: &[ListKeyEntry<ScalesPage>] = &[ListKeyEntry {
    binding: &Keys::EDIT,
    when: on_a_thing,
    action: ScalesPage::edit,
}];

impl ScalesPage {
    /// ENTER: the scale under the cursor opened.
    fn edit(&mut self, app: &mut App, row: Option<&str>) -> Option<String> {
        open_scale(app, row?);
        None
    }
}
