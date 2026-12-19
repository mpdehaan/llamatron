// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The fields above a settings page's labeled columns (a scene's and a track's Name, an instrument's Engine): their
//! values start where the first column's values start.

use llamatron_strings::labels::{MSG_INSTRUMENT_SIDE, MSG_NAME_LABEL};
use llamatron_strings::synths::MSG_INSTRUMENT_SETTINGS_TAB;

use crate::description::details::UiColumnMeasure;
use crate::testing::constants::{ENGINE_FIELD, TEST_SCENE, TEST_TRACK};
use crate::testing::UiDescriptionReader;
use crate::window::input::UiClickCount;

/// The measure of the column above the labeled columns holding a field of a label, and the measure of the first
/// labeled column, the page's last group's first, on the page shown.
fn above_and_first(
    reader: &UiDescriptionReader,
    label: &str,
) -> Option<(UiColumnMeasure, UiColumnMeasure)> {
    let groups = &reader.details()?.groups;
    let (columns, above) = groups.split_last()?;
    let columns_above = above.iter().flat_map(|group| &group.columns);
    let mut holding =
        columns_above.filter(|column| column.fields.iter().any(|field| field.label == label));
    Some((holding.next()?.measure, columns.columns.first()?.measure))
}

/// The field of a label above the labeled columns gives its label the room of the first column's labels.
fn assert_value_starts_with_first_columns(reader: &UiDescriptionReader, label: &str) {
    let measures = above_and_first(reader, label);
    assert!(measures.is_some(), "{label} stands above the page's columns");
    if let Some((above, first)) = measures {
        assert_eq!(
            above.label_cells, first.label_cells,
            "{label}'s value starts where the first column's do"
        );
    }
}

/// On a scene's Settings tab, Name's value starts where the first column's values start, under Name's label as wide as
/// the column's labels (Section's).
#[test]
fn a_scenes_name_starts_its_value_where_the_first_columns_values_start() {
    let mut reader = UiDescriptionReader::new();
    assert!(reader.click(TEST_SCENE, UiClickCount::Double), "the scene opens");
    assert_value_starts_with_first_columns(&reader, MSG_NAME_LABEL);
}

/// On a track's page, Name's value starts where the first column's values start.
#[test]
fn a_tracks_name_starts_its_value_where_the_first_columns_values_start() {
    let mut reader = UiDescriptionReader::new();
    assert!(reader.click(TEST_TRACK, UiClickCount::Double), "the track opens");
    assert_value_starts_with_first_columns(&reader, MSG_NAME_LABEL);
}

/// On an instrument's Settings tab, Engine's value starts where the engine's column's values start.
#[test]
fn an_instruments_engine_starts_its_value_where_the_first_columns_values_start() {
    let mut reader = UiDescriptionReader::new();
    assert!(reader.click(TEST_TRACK, UiClickCount::Double), "the track opens");
    assert!(reader.click(MSG_INSTRUMENT_SIDE, UiClickCount::Single));
    assert!(reader.click(MSG_INSTRUMENT_SETTINGS_TAB, UiClickCount::Single));
    assert_value_starts_with_first_columns(&reader, ENGINE_FIELD);
}
