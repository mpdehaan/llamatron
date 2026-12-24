// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Fades tab of a scene's and a pattern's page: where it stands among the tabs, its fade in and fade out with their
//! parts, a pattern's Apply, and the line under them saying what fades leave alone.

use llamatron_model::objects::choices::time_lengths::LONGEST_BARS;
use llamatron_session::input::key::Key;
use llamatron_session::navigation::page_address::PageAddress;
use llamatron_strings::labels::{
    MSG_APPLY_RAMP_PART, MSG_DETAILS_TAB, MSG_EACH_TIME_FADE_APPLY, MSG_END_RAMP_PART,
    MSG_FADES_REMARK, MSG_FADES_TAB, MSG_FADE_IN_HEADING, MSG_FADE_OUT_HEADING,
    MSG_ONCE_FADE_APPLY, MSG_OVER_RAMP_PART, MSG_START_RAMP_PART, MSG_TEMPO_RAMPS_TAB,
    MSG_VELOCITY_RAMPS_TAB,
};
use llamatron_strings::text::window::{MSG_WINDOW_GRID_TAB, MSG_WINDOW_ROLL_TAB};

use crate::description::details::{UiColumnDescription, UiColumnMeasure};
use crate::testing::constants::{TEST_SCENE, TEST_TRACK};
use crate::testing::{field_named, test_window, UiDescriptionReader};
use crate::window::input::UiClickCount;

/// The key that steps a value up.
const STEP_UP: Key = Key::Character(']');
/// A melodic pattern of the tests' set.
const MELODIC_PATTERN: &str = "verse tune";
/// The parts of a scene's fade, in their column's order.
const SCENE_PARTS: [&str; 3] = [MSG_START_RAMP_PART, MSG_END_RAMP_PART, MSG_OVER_RAMP_PART];
/// The parts of a pattern's fade, in their column's order.
const PATTERN_PARTS: [&str; 4] =
    [MSG_START_RAMP_PART, MSG_END_RAMP_PART, MSG_OVER_RAMP_PART, MSG_APPLY_RAMP_PART];

/// The columns of the page shown, in order.
fn columns(reader: &UiDescriptionReader) -> Vec<&UiColumnDescription> {
    let groups = reader.details().into_iter().flat_map(|details| &details.groups);
    groups.flat_map(|group| &group.columns).collect()
}

/// The labels of the fields under a column's heading on the page shown, in order.
fn column_labels(reader: &UiDescriptionReader, heading: &str) -> Vec<String> {
    let columns = columns(reader);
    let headed = columns.iter().filter(|column| column.heading.as_deref() == Some(heading));
    let fields = headed.flat_map(|column| &column.fields);
    fields.map(|field| field.label.clone()).collect()
}

/// The reader on a melodic pattern's page.
fn on_pattern_page() -> UiDescriptionReader {
    let mut window = test_window();
    assert!(window.open(PageAddress::pattern(MELODIC_PATTERN)));
    UiDescriptionReader::of(window)
}

/// A scene's page shows Fades right after Velocity Ramps, a column of the fade in's Start, End and Over and one of the
/// fade out's, and under them the line saying fades leave external MIDI and MIDI exports alone.
#[test]
fn a_scenes_fades_tab_follows_velocity_ramps_with_a_fade_in_and_out_and_its_remark() {
    let mut reader = UiDescriptionReader::new();
    assert!(reader.click(TEST_SCENE, UiClickCount::Double));
    let titles = reader.tab_titles();
    let velocity = titles.iter().position(|title| title == MSG_VELOCITY_RAMPS_TAB);
    assert_eq!(
        titles.get(velocity.map_or(usize::MAX, |at| at + 1)).map(String::as_str),
        Some(MSG_FADES_TAB)
    );
    assert_eq!(titles.iter().filter(|title| *title == MSG_TEMPO_RAMPS_TAB).count(), 1);
    assert!(reader.click(MSG_FADES_TAB, UiClickCount::Single));
    assert_eq!(column_labels(&reader, MSG_FADE_IN_HEADING), SCENE_PARTS);
    assert_eq!(column_labels(&reader, MSG_FADE_OUT_HEADING), SCENE_PARTS);
    assert!(reader.details_text().contains(MSG_FADES_REMARK), "{}", reader.details_text());
}

/// A scene's Velocity Ramps tab, beside Fades, shows no remark: only a tab that declares remarks shows them.
#[test]
fn a_scenes_velocity_ramps_tab_shows_no_remark() {
    let mut reader = UiDescriptionReader::new();
    assert!(reader.click(TEST_SCENE, UiClickCount::Double));
    assert!(reader.click(MSG_VELOCITY_RAMPS_TAB, UiClickCount::Single));
    assert!(!reader.details_text().contains(MSG_FADES_REMARK), "{}", reader.details_text());
}

/// A melodic pattern's page shows Fades last, after the tabs it is drawn on and its Details, each fade with its Apply
/// under its Over, and the remark under them.
#[test]
fn a_patterns_fades_tab_stands_last_with_apply_and_its_remark() {
    let mut reader = on_pattern_page();
    let tabs = [MSG_WINDOW_ROLL_TAB, MSG_WINDOW_GRID_TAB, MSG_DETAILS_TAB, MSG_FADES_TAB];
    assert_eq!(reader.tab_titles(), tabs);
    assert!(reader.click(MSG_FADES_TAB, UiClickCount::Single));
    assert_eq!(column_labels(&reader, MSG_FADE_IN_HEADING), PATTERN_PARTS);
    assert_eq!(column_labels(&reader, MSG_FADE_OUT_HEADING), PATTERN_PARTS);
    assert!(reader.details_text().contains(MSG_FADES_REMARK), "{}", reader.details_text());
}

/// A pattern's fade plays once where Apply is left alone, and `]` on Apply chooses each time, the fade out's Apply
/// left as it was.
#[test]
fn apply_offers_once_and_each_time_for_each_fade_on_its_own() {
    let mut reader = on_pattern_page();
    assert!(reader.click(MSG_FADES_TAB, UiClickCount::Single));
    let apply = |reader: &UiDescriptionReader, heading: &str| {
        let details = reader.details()?;
        let id = field_named(details, Some(heading), MSG_APPLY_RAMP_PART)?;
        details.fields().find(|field| field.id() == Some(&id)).map(|field| field.value_text.clone())
    };
    assert_eq!(apply(&reader, MSG_FADE_IN_HEADING).as_deref(), Some(MSG_ONCE_FADE_APPLY));
    let place = reader.field_place(Some(MSG_FADE_IN_HEADING), MSG_APPLY_RAMP_PART);
    assert!(reader.move_to(MSG_APPLY_RAMP_PART));
    assert_eq!(reader.cursor(), Some(place), "the fade in's Apply comes first");
    reader.press(STEP_UP);
    assert_eq!(apply(&reader, MSG_FADE_IN_HEADING).as_deref(), Some(MSG_EACH_TIME_FADE_APPLY));
    assert_eq!(apply(&reader, MSG_FADE_OUT_HEADING).as_deref(), Some(MSG_ONCE_FADE_APPLY));
}

/// The measure of the column under a heading on the page shown.
fn column_measure(reader: &UiDescriptionReader, heading: &str) -> Option<UiColumnMeasure> {
    let columns = columns(reader);
    let headed = columns.iter().find(|column| column.heading.as_deref() == Some(heading));
    headed.map(|column| column.measure)
}

/// The fade in's Over as its field shows it.
fn fade_in_over(reader: &UiDescriptionReader) -> Option<String> {
    let details = reader.details()?;
    let id = field_named(details, Some(MSG_FADE_IN_HEADING), MSG_OVER_RAMP_PART)?;
    details.fields().find(|field| field.id() == Some(&id)).map(|field| field.value_text.clone())
}

/// A gauge's column takes the room of its widest choice: as `]` steps a scene's fade in's Over from none through every
/// length to the longest, the fade in's column keeps its measure, so the fade out's column beside it never moves.
#[test]
fn a_fades_column_keeps_its_width_as_its_over_steps_through_every_length() {
    let mut reader = UiDescriptionReader::new();
    assert!(reader.click(TEST_SCENE, UiClickCount::Double));
    assert!(reader.click(MSG_FADES_TAB, UiClickCount::Single));
    assert!(reader.move_to(MSG_OVER_RAMP_PART));
    let measure = column_measure(&reader, MSG_FADE_IN_HEADING);
    assert!(measure.is_some(), "the Fades tab shows the fade in's column");
    let mut shown = vec![fade_in_over(&reader)];
    loop {
        reader.press(STEP_UP);
        let over = fade_in_over(&reader);
        assert_eq!(column_measure(&reader, MSG_FADE_IN_HEADING), measure, "at {over:?}");
        if shown.contains(&over) {
            break;
        }
        shown.push(over);
    }
    assert!(
        shown.len() > LONGEST_BARS as usize,
        "the Over stepped through every length: {shown:?}"
    );
}

/// A clip's page has no Fades tab: fades are a scene's and a pattern's (4280 B).
#[test]
fn a_clips_page_has_no_fades_tab() {
    let mut reader = UiDescriptionReader::new();
    assert!(reader.click_cell(TEST_TRACK, TEST_SCENE, UiClickCount::Double));
    assert!(!reader.tab_titles().iter().any(|title| title == MSG_FADES_TAB));
}
