// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The two halves of a track's header on Arrange: the arrows move between them and along them, ENTER on the upper
//! opens the Track page and on the lower the Instrument page, and the edits of a track act on the whole track from
//! either half.

use llamatron_model::constants::tabs::INSTRUMENT_SETTINGS;
use llamatron_model::pages::track_half::TrackHalf;
use llamatron_session::input::key::Key;
use llamatron_strings::labels::MSG_TRACK_SETTINGS_TAB;
use llamatron_strings::synths::MSG_INSTRUMENT_SETTINGS_TAB;
use llamatron_strings::text::window::{MSG_WINDOW_INSTRUMENT_CAPTION, MSG_WINDOW_TRACK_CAPTION};

use crate::description::page::UiPageDescription;
use crate::testing::constants::{RENAMED_TRACK, TEST_SCENE, TEST_TRACK};
use crate::testing::UiDescriptionReader;
use crate::window::input::UiClickCount;

/// The keys that rename, copy, paste and insert a track on Arrange.
const RENAME_KEY: Key = Key::Character('n');
const COPY_KEY: Key = Key::Character('c');
const PASTE_KEY: Key = Key::Character('v');
const INSERT_KEY: Key = Key::Character('i');

/// A reader on Arrange with the cursor on a half of the tests' track's header, put there by a click.
fn on_half(half: TrackHalf) -> UiDescriptionReader {
    let mut reader = UiDescriptionReader::new();
    let place = reader.header_half(TEST_TRACK, half).expect("the tests' track");
    assert!(reader.click_place(&place, UiClickCount::Single), "the click lands on the half");
    assert_eq!(reader.cursor(), Some(place));
    reader
}

/// The names of Arrange's tracks, in order.
fn track_names(reader: &UiDescriptionReader) -> Vec<String> {
    let Some(UiPageDescription::Arrange(arrange)) = reader.page() else { return Vec::new() };
    arrange.tracks().map(|track| track.name.clone()).collect()
}

/// The name of the track after the tests' track on Arrange.
fn next_track(reader: &UiDescriptionReader) -> String {
    let names = track_names(reader);
    let at = names.iter().position(|name| name == TEST_TRACK).expect("the tests' track");
    names.get(at + 1).cloned().expect("a track after the tests' track")
}

/// Down from the upper half of a track's header goes to its lower half, and Up from there back to the upper half.
#[test]
fn down_and_up_move_between_the_two_halves_of_a_tracks_header() {
    let mut reader = on_half(TrackHalf::Track);
    reader.press(Key::Down);
    assert_eq!(reader.cursor(), reader.instrument_header(TEST_TRACK), "Down: the lower half");
    reader.press(Key::Up);
    assert_eq!(reader.cursor(), reader.track_header(TEST_TRACK), "Up: the upper half");
}

/// Up from a clip lands on the lower half of its track's header, and Down from the lower half on the clip of the first
/// scene.
#[test]
fn up_from_a_clip_lands_on_the_lower_half_of_its_tracks_header() {
    let mut reader = UiDescriptionReader::new();
    assert!(reader.click_cell(TEST_TRACK, TEST_SCENE, UiClickCount::Single), "the clip's cell");
    reader.press(Key::Up);
    assert_eq!(reader.cursor(), reader.instrument_header(TEST_TRACK));
    reader.press(Key::Down);
    assert_eq!(reader.cursor(), reader.cell(TEST_TRACK, TEST_SCENE));
}

/// Right and Left move from track to track along either half, staying on that half.
#[test]
fn left_and_right_move_from_track_to_track_on_each_half() {
    for half in TrackHalf::ALL {
        let mut reader = on_half(half);
        reader.press(Key::Right);
        let next = next_track(&reader);
        assert_eq!(reader.cursor(), reader.header_half(&next, half), "{half:?}: Right");
        reader.press(Key::Left);
        assert_eq!(reader.cursor(), reader.header_half(TEST_TRACK, half), "{half:?}: Left");
    }
}

/// ENTER on the upper half opens the track's Track page, on its first tab, Track Settings, with none of its
/// instrument's tabs.
#[test]
fn enter_on_the_upper_half_opens_the_track_page() {
    let mut reader = on_half(TrackHalf::Track);
    reader.press(Key::Enter);
    let caption = reader.caption().unwrap_or_default();
    assert!(
        caption.starts_with(MSG_WINDOW_TRACK_CAPTION) && caption.contains(TEST_TRACK),
        "{caption}"
    );
    assert_eq!(reader.chosen_tab(), Some(MSG_TRACK_SETTINGS_TAB));
    let tabs = reader.tab_titles();
    assert!(!tabs.iter().any(|tab| tab == MSG_INSTRUMENT_SETTINGS_TAB), "{tabs:?}");
}

/// ENTER on the lower half opens the track's Instrument page, on its first tab, Instrument Settings, with none of the
/// Track page's tabs.
#[test]
fn enter_on_the_lower_half_opens_the_instrument_page() {
    let mut reader = on_half(TrackHalf::Instrument);
    reader.press(Key::Enter);
    let caption = reader.caption().unwrap_or_default();
    let is_instrument = caption.starts_with(MSG_WINDOW_INSTRUMENT_CAPTION);
    assert!(is_instrument && caption.contains(TEST_TRACK), "{caption}");
    let first = INSTRUMENT_SETTINGS.label();
    assert_eq!(reader.chosen_tab(), Some(first.as_str()));
    let tabs = reader.tab_titles();
    assert!(!tabs.iter().any(|tab| tab == MSG_TRACK_SETTINGS_TAB), "{tabs:?}");
}

/// N on the lower half renames the whole track, the cursor staying on the lower half.
#[test]
fn n_on_the_lower_half_renames_the_track_and_the_cursor_stays_there() {
    let mut reader = on_half(TrackHalf::Instrument);
    reader.press(RENAME_KEY);
    assert!(reader.type_in_box(RENAMED_TRACK), "the rename dialog takes a name");
    reader.press(Key::Enter);
    assert!(track_names(&reader).iter().any(|name| name == RENAMED_TRACK), "the track is renamed");
    assert_eq!(reader.cursor(), reader.instrument_header(RENAMED_TRACK));
}

/// C then V on the lower half copies the whole track, I inserts one after it, and Bksp deletes it after asking.
#[test]
fn copy_insert_and_delete_act_on_the_whole_track_from_the_lower_half() {
    let mut reader = on_half(TrackHalf::Instrument);
    let count = track_names(&reader).len();
    reader.press(COPY_KEY);
    reader.press(PASTE_KEY);
    reader.press(Key::Enter);
    assert_eq!(track_names(&reader).len(), count + 1, "C and V copy the track");
    let mut reader = on_half(TrackHalf::Instrument);
    reader.press(INSERT_KEY);
    assert_eq!(track_names(&reader).len(), count + 1, "I inserts a track");
    let mut reader = on_half(TrackHalf::Instrument);
    reader.press(Key::Backspace);
    reader.press(Key::Enter);
    let names = track_names(&reader);
    assert!(!names.iter().any(|name| name == TEST_TRACK), "Bksp deletes the track: {names:?}");
}
