// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Scales page: the set's scales, each with its notes,
//! its size and how much uses it, the song's own marked; ENTER opens a scale's page.

use llamatron_model::objects::setlist::Item;
use llamatron_model::schema::tables::file_format::Section;
use llamatron_names::fill;
use llamatron_strings::spoken::as_words;
use llamatron_strings::{labels, marks, named};

use crate::fields::field_page::FieldPage;
use crate::keybindings::{KeyClass, ScalesPage as Keys};
use crate::pages::list_page::{on_a_thing, Listing, NamedWords, Row, RowOffer};
use crate::pages::set::scale_page::{scale_kind_name, ScalePage};
use crate::ui::app::App;
use crate::ui::drawing::Align;
use crate::ui::page::{Identity, Named};
use crate::ui::themes::{self, Color};
use crate::uses::uses_of;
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
            let notes = named(
                marks::MSG_SCALE_NOTES_TEXT,
                &[
                    (fill::ROOT, root.as_str().into()),
                    (fill::KIND, as_words(&kind).as_str().into()),
                ],
            );
            let size = scale_kind_name(&kind).map_or(0, |kind| kind.get_shape().len());
            let uses = uses_of(setlist, Section::SCALES, name).len();
            rows.push((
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
            rename_prompt: llamatron_strings::messages::MSG_RENAME_SCALE_PROMPT,
            what: llamatron_strings::legends::MSG_SCALE_WHAT,
        })
    }

    fn offers(&self) -> &'static [RowOffer<Self>] {
        OFFERS
    }

    fn add_new(&mut self, app: &mut App) -> Option<String> {
        add_scale(app)
    }
}

/// A new scale, C major, named by its number as every new thing is, opened on its page to be changed; its name, or None
/// where the set refused it.
fn add_scale(app: &mut App) -> Option<String> {
    let word = llamatron_strings::names::MSG_NEW_SCALE_WORD;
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
static OFFERS: &[RowOffer<ScalesPage>] = &[RowOffer {
    binding: &Keys::EDIT,
    on: on_a_thing,
    act: ScalesPage::edit,
}];

impl ScalesPage {
    /// ENTER: the scale under the cursor opened.
    fn edit(&mut self, app: &mut App, row: Option<&str>) -> Option<String> {
        open_scale(app, row?);
        None
    }
}
