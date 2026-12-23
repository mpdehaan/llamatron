// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The song wizard's words as a person reads them on its page, in every style: each dropdown shows no choice twice, and
//! no row, heading or choice has a name that was given up for a plainer one.

use std::collections::BTreeSet;

use llamatron_model::commands::command::Command;
use llamatron_session::input::key::Key;
use llamatron_session::navigation::focus::{FieldId, Focus};
use llamatron_strings::labels;

use crate::testing::UiDescriptionReader;
use crate::window::input::UiClickCount;
use crate::window::tests::choose;
use crate::window::tests::song_wizard::{open_picker, show_tab, TABS};

/// The names rows and headings had, that a dropdown's choices had, and that a value's source had.
const MSG_FORMER_LABELS: [&str; 15] = [
    "Main idea",
    "MAIN IDEA",
    "THE SONG",
    "THE BAND",
    "Arc",
    "Height",
    "Busyness",
    "Long notes",
    "Who plays",
    "Enters with",
    "Change",
    "Second change",
    "Line plan",
    "Writer",
    "Shared with verse",
];
const MSG_FORMER_CHOICES: [&str; 46] = [
    "one loop",
    "refrain",
    "terraced layers",
    "drift",
    "slight",
    "clear",
    "strong",
    "rising in steps",
    "one long climb",
    "big start, drop to the verse",
    "loud choruses, quiet verses",
    "a player added each section",
    "build and drop, twice",
    "one long breakdown",
    "a peak and a quiet close",
    "a swell and a fade",
    "level",
    "straight in",
    "split note",
    "half its length",
    "layered entry",
    "snare, one beat",
    "over steady kick",
    "over steady tambourine",
    "silent beat",
    "stock figures",
    "expectation",
    "both, mixed",
    "rhythm echo",
    "opposite",
    "thinner hook",
    "out and back",
    "every line",
    "three hooks",
    "ask, answer",
    "hook, answer",
    "two pairs",
    "refrain last",
    "refrain twice",
    "line, answer",
    "turning line",
    "cells, run",
    "steps up",
    "long notes",
    "one note",
    "line, raised",
];
const MSG_FORMER_SOURCES: [&str; 2] = ["(from arc)", "(from subgenre)"];
/// The least dropdowns the wizard shows in a style, so that a walk that opened none fails.
const LEAST_DROPDOWNS: usize = 20;

/// The rows of a dropdown, each by the words of its cells.
type UiDropdownRows = Vec<Vec<String>>;

/// What the wizard shows in a style: its rows' and headings' names, its sources, and each dropdown's rows.
#[derive(Default)]
struct UiWizardWords {
    labels: BTreeSet<String>,
    values: BTreeSet<String>,
    sources: BTreeSet<String>,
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
    /// Every word of the tab shown read, while each of its items shows in turn.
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

    /// Every word the tab shows, and each of its dropdowns.
    fn read_fields(&mut self, reader: &mut UiDescriptionReader) {
        let details = reader.details().expect("the wizard's page is shown");
        let columns = details.groups.iter().flat_map(|group| &group.columns);
        self.labels.extend(columns.filter_map(|column| column.heading.clone()));
        let mut places = Vec::new();
        for field in details.fields() {
            self.labels.extend(field.heading_above.clone());
            self.labels.insert(field.label.clone());
            self.values.insert(field.value_text.clone());
            self.sources.extend(field.source_text.clone());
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

    /// Every word the wizard shows in the style it stands in, on every tab.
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

    /// Holds that no dropdown shows a choice twice.
    fn assert_no_choice_twice(&self) {
        for (label, rows) in &self.dropdowns {
            let different: BTreeSet<&Vec<String>> = rows.iter().collect();
            assert_eq!(different.len(), rows.len(), "{label}: {rows:?}");
        }
    }

    /// Holds that nothing shown has a name given up.
    fn assert_no_former_name(&self) {
        let labels: Vec<&String> = self
            .labels
            .iter()
            .filter(|label| MSG_FORMER_LABELS.contains(&label.as_str()))
            .collect();
        let rows = self.dropdowns.iter().flat_map(|(_, rows)| rows.iter().flatten());
        let choices: Vec<&String> =
            self.values.iter().chain(rows).filter(|text| is_former_choice(text)).collect();
        assert!(labels.is_empty() && choices.is_empty(), "{labels:?} {choices:?}");
        let named = |text: &&String| MSG_FORMER_SOURCES.iter().any(|source| text.contains(source));
        let cells = self.dropdowns.iter().flat_map(|(_, rows)| rows.iter().flatten());
        let sources: Vec<&String> = self.sources.iter().chain(cells).filter(named).collect();
        assert!(sources.is_empty(), "{sources:?}");
    }
}

/// Whether a choice has a name given up, alone or before the source of a value from above.
fn is_former_choice(text: &str) -> bool {
    let name = text.split(" (from").next().unwrap_or(text);
    MSG_FORMER_CHOICES.contains(&name)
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

/// In every style of every genre, each dropdown of the wizard shows each choice once, and nothing the wizard shows has
/// a name that was given up.
#[test]
fn every_dropdown_shows_each_choice_once_and_no_name_given_up_in_every_style() {
    let mut reader = UiDescriptionReader::new();
    reader.send(choose(Command::SongWizard));
    for genre in offered(&mut reader, labels::MSG_GENRE_LABEL) {
        choose_row(&mut reader, labels::MSG_GENRE_LABEL, &genre);
        for style in offered(&mut reader, labels::MSG_SUBGENRE_LABEL) {
            choose_row(&mut reader, labels::MSG_SUBGENRE_LABEL, &style);
            let words = UiWizardWords::of_style(&mut reader);
            words.assert_no_choice_twice();
            words.assert_no_former_name();
        }
    }
}
