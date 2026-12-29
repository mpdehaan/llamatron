// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The two halves of a track's header on Arrange: the arrows move between them, and ENTER on the upper opens the Track
//! page and on the lower the Instrument page.

use llamatron_model::pages::track_half::TrackHalf;
use llamatron_session::input::key::Key;
use llamatron_strings::labels::{PageName, MSG_TRACK_SETTINGS_TAB};
use llamatron_strings::synths::MSG_OSCILLATORS_TAB;

use crate::testing::constants::TEST_TRACK;
use crate::testing::UiDescriptionReader;
use crate::window::input::UiClickCount;
use crate::window::tests::context_bar::test_names::INSTRUMENT;

/// A reader on Arrange with the cursor on a half of the tests' track's header, put there by a click.
fn on_half(half: TrackHalf) -> UiDescriptionReader {
    let mut reader = UiDescriptionReader::new();
    let place = reader.header_half(TEST_TRACK, half).expect("the tests' track");
    assert!(reader.click_place(&place, UiClickCount::Single), "the click lands on the half");
    assert_eq!(reader.cursor(), Some(place));
    reader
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

/// ENTER on the upper half opens the track's Track page, on its first tab, Track Settings.
#[test]
fn enter_on_the_upper_half_opens_the_track_page() {
    let mut reader = on_half(TrackHalf::Track);
    reader.press(Key::Enter);
    assert_eq!(reader.shown_place(), Some((PageName::TRACK, TEST_TRACK)));
    assert_eq!(reader.chosen_tab(), Some(MSG_TRACK_SETTINGS_TAB));
}

/// ENTER on the lower half opens the track's Instrument page, on its first tile, Oscillators.
#[test]
fn enter_on_the_lower_half_opens_the_instrument_page() {
    let mut reader = on_half(TrackHalf::Instrument);
    reader.press(Key::Enter);
    assert_eq!(reader.shown_place(), Some((PageName::INSTRUMENT, INSTRUMENT)));
    assert!(reader.context().contains(&(PageName::TRACK, TEST_TRACK)), "{:?}", reader.context());
    assert_eq!(reader.chosen_tab(), Some(MSG_OSCILLATORS_TAB));
}
