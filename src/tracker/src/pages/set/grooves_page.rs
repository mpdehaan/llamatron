// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Grooves page, which lists the factory grooves and the set's own.

use llamatron_core::editing::value_error::ValueError;
use llamatron_model::file::constants::file_format::SetSectionWords;
use llamatron_model::objects::named::Groove;
use llamatron_model::objects::naming::new_name;
use llamatron_model::objects::setlist::uses::uses_of;
use llamatron_model::objects::setlist::Item;
use llamatron_session::document::named::is_factory_groove;
use llamatron_session::drawing::Align;
use llamatron_strings::{legends, messages, names};

use crate::fields::pickers::groove_names;
use crate::keybindings::{GroovesPage as Keys, KeyClass};
use crate::page_core::page::{HasKeyClass, Identity};
use crate::pages::list_page::{ItemWords, ListKeyEntry, ListPageContent, ListRow};
use crate::pages::one_row_editor::OneRowEditor;
use crate::pages::set::groove_editor::{groove_of, GrooveEditor};
use crate::prelude::*;
use crate::screen::themes::{self, Color};
use crate::widgets::panels::table::TableColumn;

const NEW_GROOVE_CELL_COUNT: usize = 16;

const COLUMNS: [TableColumn<'static>; 5] = [
    TableColumn {
        heading: labels::ColumnHeadings::SELECT_GROOVE,
        width: None,
        align: Align::Left,
        picks: false,
    },
    TableColumn {
        heading: labels::ColumnHeadings::FROM,
        width: Some(9),
        align: Align::Left,
        picks: false,
    },
    TableColumn {
        heading: labels::ColumnHeadings::CELLS,
        width: Some(40),
        align: Align::Left,
        picks: false,
    },
    TableColumn {
        heading: labels::ColumnHeadings::CELL,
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

pub(crate) fn numbers_text(numbers: &[Option<i64>]) -> String {
    numbers
        .iter()
        .map(|number| {
            number.map_or(marks::MSG_NO_NUMBER_MARK.to_string(), |number| number.to_string())
        })
        .collect::<Vec<_>>()
        .join(marks::MSG_NUMBER_ROW_GAP)
}

pub(crate) struct GroovesPage;

impl HasKeyClass for GroovesPage {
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

impl ListPageContent for GroovesPage {
    fn columns(&self) -> &[TableColumn<'static>] {
        &COLUMNS
    }

    fn rows(&self, app: &App) -> Vec<ListRow> {
        let setlist = app.session.document.setlist();
        let mut rows = Vec::new();
        for name in groove_names(app) {
            let (cells, length) = groove_of(app, &name);
            let source = if is_factory_groove(&name) {
                marks::MSG_FACTORY_GROOVE_SHOWN
            } else {
                marks::MSG_OWN_GROOVE_SHOWN
            };
            let uses = uses_of(setlist, SetSectionWords::GROOVES, &name).len();
            rows.push(ListRow::new(
                name.clone(),
                vec![name, source.to_string(), numbers_text(&cells), length, uses.to_string()],
            ));
        }
        rows
    }

    fn named(&self) -> Option<ItemWords> {
        Some(ItemWords {
            section: SetSectionWords::GROOVES,
            rename_prompt: messages::MSG_RENAME_GROOVE_PROMPT.to_string(),
            what: legends::MSG_GROOVE_WHAT.to_string(),
        })
    }

    fn key_entries(&self) -> &'static [ListKeyEntry<Self>] {
        KEY_ENTRIES
    }

    fn add_new(&mut self, app: &mut App) -> Option<String> {
        add_groove(app)
    }
}

fn add_groove(app: &mut App) -> Option<String> {
    let name = new_name(names::MSG_NEW_GROOVE_WORD, &groove_names(app));
    let groove = Groove::straight(NEW_GROOVE_CELL_COUNT).map_err(ValueError::into_message);
    let added = groove.and_then(|groove| {
        app.session.document.add_item(SetSectionWords::GROOVES, &name, Item::Groove(groove))
    });
    if let Err(problem) = added {
        app.refuse(&problem);
        return None;
    }
    open_groove(app, &name);
    Some(name)
}

fn open_groove(app: &mut App, name: &str) {
    let editor = GrooveEditor { name: name.to_string() };
    app.show_page(Box::new(OneRowEditor::new(editor)));
}

static KEY_ENTRIES: &[ListKeyEntry<GroovesPage>] = &[
    ListKeyEntry {
        binding: &Keys::EDIT,
        when: GroovesPage::on_a_set_groove,
        action: GroovesPage::open,
    },
    ListKeyEntry {
        binding: &Keys::VIEW,
        when: GroovesPage::on_a_factory_groove,
        action: GroovesPage::open,
    },
];

impl GroovesPage {
    fn on_a_set_groove(&self, _app: &App, row: Option<&str>) -> bool {
        row.is_some_and(|row| !is_factory_groove(row))
    }

    fn on_a_factory_groove(&self, _app: &App, row: Option<&str>) -> bool {
        row.is_some_and(is_factory_groove)
    }

    fn open(&mut self, app: &mut App, row: Option<&str>) -> Option<String> {
        open_groove(app, row?);
        None
    }
}

#[cfg(test)]
mod tests {
    use llamatron_screen_reader::reader::{go_to, press, Screen};
    use llamatron_strings::errors;

    use super::*;
    use crate::testing::scenarios::Scenario;
    use crate::testing::type_name;

    /// A built-in groove's name, which no groove of the set's own may take.
    const BUILT_IN: &str = "swing 54";

    #[test]
    fn a_groove_cannot_be_renamed_to_a_built_in_grooves_name() {
        let mut tracker = Scenario::ONE_CLIP.on_grooves();
        press(&mut tracker, &Keys::ADD);
        tracker.app.go_back();
        let grooves = tracker.app.session.document.setlist().items(SetSectionWords::GROOVES);
        let own = grooves.first().map(|(name, _)| name.clone()).expect("the groove added");
        go_to(&mut tracker, &[own.as_str()]);
        press(&mut tracker, &Keys::RENAME);
        type_name(&mut tracker, &own, BUILT_IN);
        let refused = named(errors::ERR_NAME_IN_USE, &[(fill::NAME, BUILT_IN.into())]);
        assert_eq!(Screen::of(&tracker).status(), refused);
        assert!(tracker
            .app
            .session
            .document
            .setlist()
            .item(SetSectionWords::GROOVES, &own)
            .is_some());
    }
}
