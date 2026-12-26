// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The song wizard's dropdowns as a person reads them on its page, in every style: each shows each of its choices once.

use std::collections::BTreeSet;

use llamatron_model::commands::command::Command;
use llamatron_session::input::key::Key;
use llamatron_session::navigation::focus::{FieldId, Focus};
use llamatron_strings::labels;

use crate::testing::UiDescriptionReader;
use crate::window::input::UiClickCount;
use crate::window::tests::choose;
use crate::window::tests::song_wizard::{open_picker, show_tab, TABS};

/// The least dropdowns the wizard shows in a style, so that a walk that opened none fails.
const LEAST_DROPDOWNS: usize = 20;

/// The rows of a dropdown, each by the words of its cells.
type UiDropdownRows = Vec<Vec<String>>;

/// What the wizard shows in a style: each dropdown's rows, by its field's label.
#[derive(Default)]
struct UiWizardWords {
    dropdowns: Vec<(String, UiDropdownRows)>,
}

/// The rows of the dropdown a click on a field opens, closed again; none for a field that opens none.
fn dropdown_rows(reader: &mut UiDescriptionReader, field: &Focus) -> UiDropdownRows {
    assert!(reader.click_place(field, UiClickCount::Single));
    let rows = reader.subwindow_cells();
    if reader.is_subwindow_open() {
        reader.press(Key::Escape);
    }
    rows
}

impl UiWizardWords {
    /// Every dropdown of the tab shown read, while each of its items shows in turn.
    fn read_tab(&mut self, reader: &mut UiDescriptionReader) {
        let items = reader.tab_items();
        if items.is_empty() {
            self.read_fields(reader);
        }
        for item in items {
            assert!(reader.click_tab_item(&item), "{item}");
            self.read_fields(reader);
        }
    }

    /// Every dropdown the tab shows read.
    fn read_fields(&mut self, reader: &mut UiDescriptionReader) {
        let details = reader.details().expect("the wizard's page is shown");
        let mut places = Vec::new();
        for field in details.fields() {
            let opens_none = |id: &&FieldId| matches!(id, FieldId::Item(_) | FieldId::NewItem);
            let id = field.id().filter(|id| !opens_none(id));
            places.extend(id.map(|id| (field.label.clone(), Focus::Field(id.clone()))));
        }
        for (label, place) in places {
            let rows = dropdown_rows(reader, &place);
            if !rows.is_empty() {
                self.dropdowns.push((label, rows));
            }
        }
    }

    /// Every dropdown the wizard shows in the style it is in, on every tab.
    fn of_style(reader: &mut UiDescriptionReader) -> UiWizardWords {
        let mut words = UiWizardWords::default();
        for title in TABS {
            show_tab(reader, title);
            words.read_tab(reader);
        }
        show_tab(reader, labels::MSG_WIZARD_GENRE_TAB);
        assert!(words.dropdowns.len() >= LEAST_DROPDOWNS, "{:?}", words.dropdowns);
        words
    }

    /// Checks that no dropdown shows a choice twice.
    fn assert_no_choice_twice(&self) {
        for (label, rows) in &self.dropdowns {
            let different: BTreeSet<&Vec<String>> = rows.iter().collect();
            assert_eq!(different.len(), rows.len(), "{label}: {rows:?}");
        }
    }
}

/// The rows a field's dropdown offers, the dropdown closed again.
fn offered(reader: &mut UiDescriptionReader, label: &str) -> Vec<String> {
    let rows = open_picker(reader, label);
    reader.press(Key::Escape);
    rows
}

/// A row of a field's dropdown chosen.
fn choose_row(reader: &mut UiDescriptionReader, label: &str, row: &str) {
    open_picker(reader, label);
    assert!(reader.click_subwindow_row(row), "{label} offers {row}");
}

/// In every style of every genre, each dropdown of the wizard shows each choice once.
#[test]
fn every_dropdown_shows_each_choice_once_in_every_style() {
    let mut reader = UiDescriptionReader::new();
    reader.send(choose(Command::SongWizard));
    for genre in offered(&mut reader, labels::MSG_GENRE_LABEL) {
        choose_row(&mut reader, labels::MSG_GENRE_LABEL, &genre);
        for style in offered(&mut reader, labels::MSG_SUBGENRE_LABEL) {
            choose_row(&mut reader, labels::MSG_SUBGENRE_LABEL, &style);
            let words = UiWizardWords::of_style(&mut reader);
            words.assert_no_choice_twice();
        }
    }
}
