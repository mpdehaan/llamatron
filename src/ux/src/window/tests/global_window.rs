// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The window Global: its MIDI Input settings change the global settings, never the set (3639 A); Bksp on Audition
//! velocity leaves the keys their own velocity (3556 A); and on every tab of the window and of the set's page, keys of
//! the MIDI input sound the instrument a MIDI input is tried on, writing nothing (3640 A).

use llamatron_midi::{NOTE_OFF, NOTE_ON};
use llamatron_model::commands::command::Command;
use llamatron_model::objects::instrument::listened_instrument::ListenInstrument;
use llamatron_playback::realtime::keyboard::KeyMessage;
use llamatron_playback::realtime::keys::KeyEngine;
use llamatron_session::input::key::Key;
use llamatron_strings::labels::{
    MSG_ANY_CHANNEL, MSG_AUDIO_TAB, MSG_AUDITION_VELOCITY_LABEL, MSG_KEYBOARD_VELOCITY,
    MSG_MIDI_TAB, MSG_SET_DEFAULTS_TAB, MSG_SET_INFO_TAB, MSG_SONG_INFO_TAB, MSG_SONG_SETTINGS_TAB,
};
use llamatron_strings::synths::MSG_CHANNEL_LABEL;

use crate::description::details::UiFieldControl;
use crate::testing::UiDescriptionReader;
use crate::window::input::{UiChosenAction, UiClickCount, UiUserInput};
use crate::window::tests::choose;

/// A key of the MIDI input, on its first channel, struck at this velocity.
const KEY: u8 = 60;
const CHANNEL: u8 = 0;
const VELOCITY: u8 = 90;
/// The velocity a key is let go at.
const RELEASE_VELOCITY: u8 = 0;
/// Channel's value after `]` from Any, as Channel steps.
const STEPPED_CHANNEL: i64 = 2;
/// The Audition velocity a person starts with.
const AUDITION_VELOCITY: i64 = 100;
/// The key that steps a value up.
const STEP_UP: char = ']';

/// The window Global opened by the gear, on its MIDI tab.
pub(super) fn open_midi_settings(reader: &mut UiDescriptionReader) {
    reader.send(choose(Command::GlobalSettings));
    assert!(reader.click(MSG_MIDI_TAB, UiClickCount::Single), "the window has its MIDI tab");
}

/// The tests' set, the window Global open on its MIDI tab.
fn on_midi_settings() -> UiDescriptionReader {
    let mut reader = UiDescriptionReader::new();
    open_midi_settings(&mut reader);
    reader
}

/// `]` on Channel steps it, the set left with no unsaved changes, and Undo leaves it as it is (3639 A).
#[test]
fn a_global_setting_stepped_leaves_the_set_unchanged_and_no_undo_takes_it_back() {
    let mut reader = on_midi_settings();
    assert!(reader.click(MSG_CHANNEL_LABEL, UiClickCount::Single), "the MIDI tab shows Channel");
    reader.press(Key::Character(STEP_UP));
    let stepped = STEPPED_CHANNEL.to_string();
    assert_eq!(reader.value(MSG_CHANNEL_LABEL), Some(stepped.as_str()));
    assert!(!reader.window().session.document.is_dirty(), "the set has no unsaved changes");
    reader.send(UiUserInput::Action(UiChosenAction { action: Command::Undo }));
    assert_eq!(reader.value(MSG_CHANNEL_LABEL), Some(stepped.as_str()), "Undo leaves Channel");
}

/// Channel is a gauge that shows Any where no channel is chosen, and Bksp on a channel chosen gives Any back.
#[test]
fn channel_is_a_gauge_that_bksp_gives_back_to_any() {
    let mut reader = on_midi_settings();
    let control = reader.field(MSG_CHANNEL_LABEL).map(|field| field.control.clone());
    assert!(matches!(control, Some(UiFieldControl::Gauge { .. })), "{control:?}");
    assert_eq!(reader.value(MSG_CHANNEL_LABEL), Some(MSG_ANY_CHANNEL));
    assert!(reader.click(MSG_CHANNEL_LABEL, UiClickCount::Single));
    reader.press(Key::Character(STEP_UP));
    assert_ne!(reader.value(MSG_CHANNEL_LABEL), Some(MSG_ANY_CHANNEL), "a channel is chosen");
    reader.press(Key::Backspace);
    assert_eq!(reader.value(MSG_CHANNEL_LABEL), Some(MSG_ANY_CHANNEL));
}

/// Bksp on Audition velocity, 100 at the start, shows (keyboard) (3556 A).
#[test]
fn bksp_on_audition_velocity_shows_the_keyboards_own_velocity() {
    let mut reader = on_midi_settings();
    let starting = AUDITION_VELOCITY.to_string();
    assert_eq!(reader.value(MSG_AUDITION_VELOCITY_LABEL), Some(starting.as_str()));
    assert!(reader.click(MSG_AUDITION_VELOCITY_LABEL, UiClickCount::Single));
    reader.press(Key::Backspace);
    assert_eq!(reader.value(MSG_AUDITION_VELOCITY_LABEL), Some(MSG_KEYBOARD_VELOCITY));
}

/// The tabs of the window Global and of the set's page, each with the command that opens where it is.
const TABS: [(Command, &str); 6] = [
    (Command::GlobalSettings, MSG_AUDIO_TAB),
    (Command::GlobalSettings, MSG_MIDI_TAB),
    (Command::SongSettings, MSG_SET_INFO_TAB),
    (Command::SongSettings, MSG_SET_DEFAULTS_TAB),
    (Command::SongSettings, MSG_SONG_INFO_TAB),
    (Command::SongSettings, MSG_SONG_SETTINGS_TAB),
];

/// On each tab of the window Global and of the set's page, a key of the MIDI input sounds the instrument a MIDI input
/// is tried on until it is let go, and the set is left as it was (3640 A).
#[test]
fn on_every_tab_a_midi_key_sounds_the_trial_instrument_until_it_is_let_go() {
    let before = UiDescriptionReader::new().window().session.document.setlist().clone();
    for (command, tab) in TABS {
        let mut reader = UiDescriptionReader::new();
        reader.send(choose(command));
        assert!(reader.click(tab, UiClickCount::Single), "{command:?} shows its {tab} tab");
        let session = &reader.window().session;
        let listened = session.keys_instrument();
        assert_eq!(listened, Some(ListenInstrument::Trial), "on {tab}");
        reader.take_midi_key(
            KeyMessage::from_bytes(&[NOTE_ON | CHANNEL, KEY, VELOCITY]).expect("a key pressed"),
        );
        let keys = reader.window().session.playback.keys();
        assert_eq!(keys.sounding().len(), 1, "the key sounds on {tab}");
        assert_eq!(keys.engines(), [KeyEngine::Listen], "through Listen's engine (4041 A)");
        let released = KeyMessage::from_bytes(&[NOTE_OFF | CHANNEL, KEY, RELEASE_VELOCITY]);
        reader.take_midi_key(released.expect("a key let go"));
        assert!(reader.window().session.playback.keys().sounding().is_empty(), "let go on {tab}");
        assert_eq!(reader.window().session.document.setlist(), &before, "nothing is written");
    }
}
