// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Grooves page: the factory grooves every set has,
//! then the set's own, each with its cells, its cell length and its uses; a factory groove can only be looked at and copied.

use llamatron_engine::groove::FACTORY_GROOVES;
use llamatron_model::objects::named::Groove;
use llamatron_model::objects::naming::new_name;
use llamatron_model::objects::setlist::Item;
use llamatron_model::schema::tables::file_format::Section;
use llamatron_strings::{labels, marks, names};

use crate::keybindings::{GroovesPage as Keys, KeyClass};
use crate::pages::list_page::{Listing, NamedWords, Row, RowOffer, SharedKey, EVERY_SHARED_KEY};
use crate::pages::one_row_editor::OneRowEditor;
use crate::pages::set::groove_editor::{groove_of, GrooveEditor};
use crate::ui::app::App;
use crate::ui::drawing::Align;
use crate::ui::page::{Identity, Named};
use crate::ui::themes::{self, Color};
use crate::uses::uses_of;
use crate::widgets::panels::table::TableColumn;

/// How many cells a new groove has: one bar of straight 16ths.
const GROOVE_CELLS: usize = 16;

const COLUMNS: [TableColumn<'static>; 5] = [
    TableColumn {
        heading: labels::Column::SELECT_GROOVE,
        width: None,
        align: Align::Left,
        picks: false,
    },
    TableColumn {
        heading: labels::Column::FROM,
        width: Some(9),
        align: Align::Left,
        picks: false,
    },
    TableColumn {
        heading: labels::Column::CELLS,
        width: Some(40),
        align: Align::Left,
        picks: false,
    },
    TableColumn {
        heading: labels::Column::CELL,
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

/// Whether a groove is one of the factory grooves.
pub fn is_factory(name: &str) -> bool {
    FACTORY_GROOVES.iter().any(|(found, _, _)| *found == name)
}

/// Every groove a song can choose: the factory ones, then the set's own.
pub fn groove_names(app: &App) -> Vec<String> {
    let mut names: Vec<String> = FACTORY_GROOVES
        .iter()
        .map(|(name, _, _)| name.to_string())
        .collect();
    names.extend(
        app.document
            .get_setlist()
            .items(Section::GROOVES)
            .iter()
            .map(|(name, _)| name.clone()),
    );
    names
}

/// Numbers with a space between them and a dash for each that isn't set, like 74 - - 1.
pub fn numbers_text(numbers: &[Option<i64>]) -> String {
    numbers
        .iter()
        .map(|number| {
            number.map_or(marks::MSG_NO_NUMBER_MARK.to_string(), |number| {
                number.to_string()
            })
        })
        .collect::<Vec<_>>()
        .join(marks::MSG_NUMBER_ROW_GAP)
}

pub struct GroovesPage;

impl Named for GroovesPage {
    fn name(&self) -> &'static str {
        "GroovesPage"
    }

    fn class(&self) -> &'static KeyClass {
        &Keys::CLASS
    }
}

impl Identity for GroovesPage {
    fn crumbs(&self, _app: &App) -> Vec<String> {
        vec![labels::Crumb::GROOVES.to_string()]
    }

    fn theme(&self) -> Option<Color> {
        Some(themes::GROOVES)
    }
}

impl Listing for GroovesPage {
    fn columns(&self) -> &[TableColumn<'static>] {
        &COLUMNS
    }

    fn rows(&self, app: &App) -> Vec<Row> {
        let setlist = app.document.get_setlist();
        let mut rows = Vec::new();
        for name in groove_names(app) {
            let (cells, length) = groove_of(app, &name);
            let source = if is_factory(&name) {
                marks::MSG_FACTORY_GROOVE_SHOWN
            } else {
                marks::MSG_OWN_GROOVE_SHOWN
            };
            let uses = uses_of(setlist, Section::GROOVES, &name).len();
            rows.push((
                name.clone(),
                vec![
                    name,
                    source.to_string(),
                    numbers_text(&cells),
                    length,
                    uses.to_string(),
                ],
            ));
        }
        rows
    }

    fn named(&self) -> Option<NamedWords> {
        Some(NamedWords {
            section: Section::GROOVES,
            rename_prompt: llamatron_strings::messages::MSG_RENAME_GROOVE_PROMPT,
            what: llamatron_strings::legends::MSG_GROOVE_WHAT,
        })
    }

    fn offers(&self) -> &'static [RowOffer<Self>] {
        OFFERS
    }

    fn add_new(&mut self, app: &mut App) -> Option<String> {
        Some(add_groove(app))
    }

    /// A factory groove can only be copied; a groove of the set's has every shared key.
    fn shared_keys(&self, _app: &App, row: &str) -> &'static [SharedKey] {
        if is_factory(row) {
            &[SharedKey::Copy]
        } else {
            &EVERY_SHARED_KEY
        }
    }
}

/// A new straight groove, named as new grooves are, opened in its editor; its name.
fn add_groove(app: &mut App) -> String {
    let name = new_name(names::MSG_NEW_GROOVE_WORD, &groove_names(app));
    let groove = Groove::straight(GROOVE_CELLS);
    app.document.change_set(|setlist| {
        setlist.add_item(Section::GROOVES, &name, Item::Groove(groove));
    });
    open_groove(app, &name);
    name
}

/// Open a groove's editor.
fn open_groove(app: &mut App, name: &str) {
    let editor = GrooveEditor {
        name: name.to_string(),
    };
    app.show_page(Box::new(OneRowEditor::new(editor)));
}

/// The Grooves page's own keys: ENTER edits a groove of the set's and views a factory groove.
static OFFERS: &[RowOffer<GroovesPage>] = &[
    RowOffer {
        binding: &Keys::EDIT,
        on: GroovesPage::on_a_set_groove,
        act: GroovesPage::open,
    },
    RowOffer {
        binding: &Keys::VIEW,
        on: GroovesPage::on_a_factory_groove,
        act: GroovesPage::open,
    },
];

impl GroovesPage {
    /// Whether the cursor is on a groove the set holds.
    fn on_a_set_groove(&self, _app: &App, row: Option<&str>) -> bool {
        row.is_some_and(|row| !is_factory(row))
    }

    /// Whether the cursor is on a factory groove.
    fn on_a_factory_groove(&self, _app: &App, row: Option<&str>) -> bool {
        row.is_some_and(is_factory)
    }

    /// ENTER: the groove under the cursor opened.
    fn open(&mut self, app: &mut App, row: Option<&str>) -> Option<String> {
        open_groove(app, row?);
        None
    }
}
