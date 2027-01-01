// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What the tab shown shows: something, a value for every setting, every text and every title of what a setting opens
//! with its own words in it, each place once, and never a row of one tab that is not a block of settings.

use llamatron_session::navigation::focus::{FieldId, Focus};
use llamatron_strings::synths::MSG_PRESET_LABEL;
use llamatron_strings::template::FIELD_OPENING;

use crate::description::details::{UiFieldControl, UiFieldDescription};
use crate::testing::UiDescriptionReader;

/// Whether a field is a setting's that shows no value. A switch and a row of steps show theirs without text, and an
/// instrument's Preset is blank where its sound is no preset's.
fn is_blank_setting(field: &UiFieldDescription) -> bool {
    let is_setting = matches!(field.id(), Some(FieldId::Setting { .. }));
    let is_drawn =
        matches!(field.control, UiFieldControl::Toggle { .. } | UiFieldControl::Steps { .. });
    is_setting && !is_drawn && field.label != MSG_PRESET_LABEL && field.value_text.is_empty()
}

/// Every place of the page shown that a click or the cursor goes to.
fn places(reader: &UiDescriptionReader) -> Vec<Focus> {
    let places = reader.page().map(|page| page.places()).unwrap_or_default();
    places.into_iter().map(|(_, place)| place).collect()
}

/// The full label of each setting of the tab shown and the titles of the box and the list that it opens.
fn labels_and_titles(reader: &UiDescriptionReader) -> Vec<String> {
    let fields = reader.details().into_iter().flat_map(|page| page.fields());
    let subjects = fields.filter_map(|field| field.subject.as_ref());
    let words = subjects.filter_map(|subject| {
        let (window, (rows, _)) = (reader.window(), subject.row()?);
        let row = window.field_row(subject)?;
        let (dialog, _) = window.typing_dialog(subject)?;
        Some([Some(rows.labels(&row).full), Some(dialog.title), row.list_title])
    });
    words.flatten().flatten().collect()
}

/// Whether the page shows one tab as a row of them; a tab that is a tile is a block of settings, whose title it shows.
fn has_row_of_one_tab(reader: &UiDescriptionReader) -> bool {
    let tabs = reader.details().map(|page| page.tabs.labels.as_slice()).unwrap_or_default();
    matches!(tabs, [only] if only.tile.is_none())
}

/// What is wrong with what the tab shown shows, and with the titles of what it opens.
pub(super) fn faults(reader: &UiDescriptionReader) -> Vec<String> {
    let places = places(reader);
    let mut faults = Vec::new();
    if places.iter().all(|place| matches!(place, Focus::Tab(_))) {
        faults.push("the tab shows nothing".to_string());
    }
    for (at, place) in places.iter().enumerate() {
        if places[..at].contains(place) {
            faults.push(format!("{place:?} is the place of more than one thing"));
        }
    }
    if has_row_of_one_tab(reader) {
        faults.push("the page shows a row of one tab".to_string());
    }
    let fields = reader.details().into_iter().flat_map(|page| page.fields());
    let blank = fields.filter(|field| is_blank_setting(field));
    faults.extend(blank.map(|field| format!("{} shows no value", field.label)));
    let (text, titles) = (reader.details_text(), labels_and_titles(reader));
    let words = text.lines().chain(titles.iter().map(String::as_str));
    let unfilled = words.filter(|line| line.contains(FIELD_OPENING));
    faults.extend(unfilled.map(|line| format!("the words of {line:?} are not all filled in")));
    faults
}
