// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Home, as a person presses it (3536 B, 3643 A): the cursor goes to the first thing of the region the keys are in, its
//! topmost, on Arrange, on a page of sides (its first side), of tabs (its first tab) or of neither (its upper left
//! field) and in the sidebar; in a pattern's drawing to its first step; never in the legend.

use llamatron_model::commands::command::Command;
use llamatron_model::constants::tabs;
use llamatron_session::input::key::Key;
use llamatron_session::navigation::focus::{FieldId, Focus};
use llamatron_strings::labels::{
    MSG_GLOBAL_TAB, MSG_INSTRUMENT_SIDE, MSG_SONG_TAB, MSG_TRACK_SIDE,
};
use llamatron_strings::synths::{MSG_FILTER_TAB, MSG_OSCILLATORS_TAB};
use llamatron_strings::text::labels::PageName;
use llamatron_strings::text::window::ActionTitle;

use super::choose;
use crate::description::details::UiDetailsDescription;
use crate::testing::constants::{MATRIX_TRACK, TEST_SCENE, TEST_TRACK};
use crate::testing::UiDescriptionReader;
use crate::window::input::UiClickCount;
use crate::window::pattern_edits_tests::{
    down_into_drawing, melodic_pattern, on_pattern, wizard_song,
};
use crate::window::UiWindow;

/// A clip of the tests' set, by its track and scene.
const CLIP_TRACK: &str = TEST_TRACK;
const CLIP_SCENE: &str = TEST_SCENE;
/// The presses that move a cursor away from where it starts.
const AWAY: [Key; 3] = [Key::Down, Key::Down, Key::Down];
/// The presses along a drawing's steps.
const ALONG_STEPS: [Key; 2] = [Key::Right, Key::Right];
/// A pattern's first step.
const FIRST_STEP: usize = 0;
/// A track of the tests' set that plays a built-in synth, and the label of its oscillators' Wave.
const SYNTH_TRACK: &str = MATRIX_TRACK;
const WAVE: &str = "Wave";

/// Each key pressed in turn.
fn press_each(reader: &mut UiDescriptionReader, keys: &[Key]) {
    for key in keys {
        reader.press(*key);
    }
}

/// On Arrange, Home from a clip puts the cursor on the corner, and the legend does not show Home.
#[test]
fn home_on_arrange_puts_the_cursor_on_the_corner() {
    let mut reader = UiDescriptionReader::new();
    assert!(reader.click_cell(CLIP_TRACK, CLIP_SCENE, UiClickCount::Single), "a clip of the set");
    assert_eq!(reader.cursor(), reader.cell(CLIP_TRACK, CLIP_SCENE), "the cursor on the clip");
    reader.press(Key::Home);
    assert_eq!(reader.cursor(), Some(Focus::Corner));
    assert!(!reader.click_legend(ActionTitle::HOME), "the legend leaves Home to the keys list");
}

/// On the set's page, Home from a field of its Song tab shows its first tab, Global, the cursor on it.
#[test]
fn home_on_a_page_of_tabs_shows_its_first_tab_with_the_cursor_on_it() {
    let mut reader = UiDescriptionReader::new();
    reader.send(choose(Command::SetSettings));
    assert!(reader.click(MSG_SONG_TAB, UiClickCount::Single), "the Song tab");
    reader.press(Key::Down);
    assert!(matches!(reader.cursor(), Some(Focus::Field(_))), "the cursor on a field of Song");
    reader.press(Key::Home);
    assert_eq!(reader.chosen_tab(), Some(MSG_GLOBAL_TAB));
    assert_eq!(reader.cursor(), Some(reader.tab_place(MSG_GLOBAL_TAB)));
}

/// A track's page opened on its Instrument side on a tab, the cursor on a field of it.
fn on_instrument_field(
    tab: &str,
    field: impl Fn(&UiDetailsDescription) -> Option<FieldId>,
) -> UiDescriptionReader {
    let mut reader = UiDescriptionReader::new();
    assert!(reader.click(SYNTH_TRACK, UiClickCount::Double), "the track opens");
    assert!(reader.click(MSG_INSTRUMENT_SIDE, UiClickCount::Single), "its Instrument side");
    assert!(reader.click(tab, UiClickCount::Single), "the tab");
    let place = reader.details().and_then(field).map(Focus::Field);
    let place = place.expect("the tab has the field");
    assert!(reader.click_place(&place, UiClickCount::Single), "the field");
    // One click on a field of choices opens its picker, which ESC closes, the cursor staying on the field.
    if reader.is_subwindow_open() {
        reader.press(Key::Escape);
    }
    assert!(!reader.is_subwindow_open(), "no picker open");
    assert_eq!(reader.cursor(), Some(place), "the cursor on the field");
    reader
}

/// Home on a track's page shows its Track side with the cursor on Track.
fn assert_home_shows_the_track_side(mut reader: UiDescriptionReader) {
    reader.press(Key::Home);
    assert_eq!(reader.chosen_side(), Some(MSG_TRACK_SIDE));
    assert_eq!(reader.cursor(), Some(reader.tab_place(MSG_TRACK_SIDE)));
}

/// On a track's Instrument side, Home from Wave on the Oscillators tab shows the Track side, the cursor on Track.
#[test]
fn home_from_wave_on_the_instrument_side_puts_the_cursor_on_track() {
    let wave = |details: &UiDetailsDescription| {
        details.fields().find(|field| field.label == WAVE).and_then(|field| field.id().cloned())
    };
    assert_home_shows_the_track_side(on_instrument_field(MSG_OSCILLATORS_TAB, wave));
}

/// On a track's Instrument side, Home from the lowest field of the Filter tab does the same.
#[test]
fn home_from_deep_in_another_tab_puts_the_cursor_on_track() {
    let lowest = |details: &UiDetailsDescription| {
        details.fields().filter_map(|field| field.id().cloned()).last()
    };
    assert_home_shows_the_track_side(on_instrument_field(MSG_FILTER_TAB, lowest));
}

/// On a draw's page, a page of neither sides nor tabs, Home from a lower field puts the cursor on its upper left field.
#[test]
fn home_on_a_page_of_neither_sides_nor_tabs_puts_the_cursor_on_its_upper_left_field() {
    let mut reader = UiDescriptionReader::new();
    assert!(reader.click_mode(PageName::DRAWS), "the sidebar's Draws mode");
    let rows = reader.sidebar().map(|sidebar| sidebar.list.rows.clone()).unwrap_or_default();
    let row = rows.first().expect("the set has a draw");
    assert!(reader.click(row.name(), UiClickCount::Double), "the draw's page");
    let details = reader.details().expect("a draw's page");
    assert!(
        details.sides.labels.is_empty() && details.tabs.labels.is_empty(),
        "neither sides nor tabs"
    );
    let first_column = details.groups.first().and_then(|group| group.columns.first());
    let fields = first_column.map(|column| &column.fields);
    let ids: Vec<FieldId> =
        fields.into_iter().flatten().filter_map(|field| field.id().cloned()).collect();
    let (Some(upper_left), Some(lower)) = (ids.first(), ids.last()) else {
        panic!("the draw's page has fields");
    };
    let (upper_left, lower) = (Focus::Field(upper_left.clone()), Focus::Field(lower.clone()));
    assert_ne!(upper_left, lower, "the first column has two fields");
    assert!(reader.click_place(&lower, UiClickCount::Single), "a lower field");
    reader.press(Key::Home);
    assert_eq!(reader.cursor(), Some(upper_left));
}

/// In the sidebar's list, Home from a row further down puts the sidebar's cursor on its first row.
#[test]
fn home_in_the_sidebar_puts_its_cursor_on_the_first_row() {
    let mut reader = UiDescriptionReader::new();
    assert!(reader.click_mode(PageName::PATTERNS), "the sidebar's Patterns mode");
    press_each(&mut reader, &AWAY);
    let rows = reader.sidebar().map(|sidebar| sidebar.list.places()).unwrap_or_default();
    let first = rows.into_iter().next().map(|(_, place)| place);
    assert!(first.is_some(), "the list has rows");
    assert_ne!(reader.sidebar_cursor(), first, "the cursor stands further down");
    reader.press(Key::Home);
    assert_eq!(reader.sidebar_cursor(), first);
}

/// Where a pattern's step is under the cursor.
fn cursor_step(window: &UiWindow) -> Option<usize> {
    let shown = window.shown_pattern()?;
    Some(shown.page(&window.session.document).note_place().step)
}

/// In a pattern's piano roll, Home from a later step puts the cursor on the first step, still in the roll.
#[test]
fn home_in_the_piano_roll_puts_the_cursor_on_the_first_step() {
    let mut window = on_pattern(&melodic_pattern(&wizard_song()));
    down_into_drawing(&mut window, tabs::ROLL);
    let mut reader = UiDescriptionReader::of(window);
    press_each(&mut reader, &ALONG_STEPS);
    assert_ne!(cursor_step(reader.window()), Some(FIRST_STEP), "the cursor stands further on");
    reader.press(Key::Home);
    assert_eq!(cursor_step(reader.window()), Some(FIRST_STEP));
    assert_eq!(reader.cursor(), Some(Focus::GridCell), "the cursor stays in the roll");
}
