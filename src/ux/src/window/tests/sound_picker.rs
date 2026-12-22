// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! L on an instrument's GM sound picker, as the text UI's sound dialog had it: the sound under the picker's cursor tried
//! once through the instrument, L again stopping it, as do a move of the cursor, a choice and ESC; refused where the
//! instrument cannot sound.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_model::objects::instrument::GM_SOUND;
use llamatron_playback::offline::fluidsynth_installed;
use llamatron_playback::realtime::test_clock::TestClock;
use llamatron_session::input::key::Key;
use llamatron_strings::labels::MSG_FLUIDSYNTH_ENGINE;
use llamatron_strings::synths::{MSG_GM_SOUND_LABEL, MSG_INSTRUMENT_SETTINGS_TAB, MSG_VOICE_TAB};

use crate::testing::constants::{ENGINE_FIELD, TEST_TRACK};
use crate::testing::{test_window, UiDescriptionReader};
use crate::window::input::UiClickCount;

/// The key of Listen.
const LISTEN_KEY: Key = Key::Character('l');

/// A track's instrument made a FluidSynth one, by its Engine picker, and its GM sound's picker opened, by clicks; what
/// plays runs on a test's clock that stands still, so that a sound tried sounds until it is stopped.
fn open_sound_picker() -> UiDescriptionReader {
    let mut window = test_window();
    window.session.playback.use_test_clock(&TestClock::default());
    let mut reader = UiDescriptionReader::of(window);
    assert!(reader.open_instrument(TEST_TRACK), "the track's Instrument page opens");
    assert!(reader.click(MSG_INSTRUMENT_SETTINGS_TAB, UiClickCount::Single));
    assert!(reader.click(ENGINE_FIELD, UiClickCount::Single), "the Engine's picker opens");
    assert!(reader.click_subwindow_row(MSG_FLUIDSYNTH_ENGINE), "FluidSynth is chosen");
    assert!(reader.click(MSG_VOICE_TAB, UiClickCount::Single));
    assert!(reader.click(MSG_GM_SOUND_LABEL, UiClickCount::Single), "the sound's picker opens");
    assert!(reader.is_subwindow_open(), "the sound's picker is open");
    assert!(reader.search_line().is_none(), "its letters are its own keys");
    reader
}

/// The sound under the open picker's cursor, by its number.
fn sound_under_cursor(reader: &UiDescriptionReader) -> Option<i64> {
    reader.window().session.sound_under_cursor().map(|(_, sound)| sound)
}

/// The sound being tried, by its number.
fn sound_tried(reader: &UiDescriptionReader) -> Option<i64> {
    reader.window().session.playback.preview().playing_sound()
}

/// L on the open sound picker: whether the sound under its cursor is tried; where FluidSynth is not installed, L is
/// refused and says so.
fn try_sound(reader: &mut UiDescriptionReader) -> bool {
    let sound = sound_under_cursor(reader);
    assert!(sound.is_some(), "the picker's cursor is on a numbered sound");
    reader.press(LISTEN_KEY);
    if !fluidsynth_installed() {
        let refused = reader.status().is_some_and(|status| status.is_refusal);
        assert!(refused, "L is refused where FluidSynth is not installed");
        return false;
    }
    assert_eq!(sound_tried(reader), sound, "L tries the sound under the cursor");
    true
}

#[test]
fn l_on_a_sound_picker_tries_the_sound_under_its_cursor_and_l_again_stops_it() {
    let mut reader = open_sound_picker();
    if !try_sound(&mut reader) {
        return;
    }
    reader.press(LISTEN_KEY);
    assert_eq!(sound_tried(&reader), None, "L again stops it");
    assert!(reader.is_subwindow_open(), "the picker stays open");
}

#[test]
fn a_move_of_the_sound_pickers_cursor_stops_the_sound_tried() {
    let mut reader = open_sound_picker();
    if !try_sound(&mut reader) {
        return;
    }
    reader.press(Key::Down);
    assert_eq!(sound_tried(&reader), None, "the cursor's move stops it");
}

#[test]
fn a_sound_chosen_in_its_picker_stops_the_sound_tried() {
    let mut reader = open_sound_picker();
    let before = sound_under_cursor(&reader);
    reader.press(Key::Down);
    let sound = sound_under_cursor(&reader);
    assert_ne!(sound, before, "the cursor is on another sound");
    if !try_sound(&mut reader) {
        return;
    }
    reader.press(Key::Enter);
    assert_eq!(sound_tried(&reader), None, "the choice stops it");
    let instrument = reader.window().session.sounding_instrument().expect("the Instrument page");
    let setlist = reader.window().session.document.setlist();
    let chosen = setlist.instrument(&instrument).and_then(|held| held.own(&GM_SOUND));
    assert_eq!(chosen, sound, "the sound tried is chosen");
}

#[test]
fn esc_on_the_sound_picker_stops_the_sound_tried() {
    let mut reader = open_sound_picker();
    if !try_sound(&mut reader) {
        return;
    }
    reader.press(Key::Escape);
    assert!(!reader.is_subwindow_open(), "ESC closes the picker");
    assert_eq!(sound_tried(&reader), None, "and stops the sound");
}
