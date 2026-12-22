// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! An edit made while the song plays, as a person hears it: an edit of an instrument's sound at once, at the window's
//! next tick, the song not rendered again; an edit of the music once the set has stayed unchanged for the settle.

use llamatron_document::testing::found::track_named;
use llamatron_model::commands::command::Command;
use llamatron_playback::realtime::transport::LIVE_SETTLE;
use llamatron_playback::sound_spec::{synth_spec, SetGiven};
use llamatron_session::input::key::Key;
use llamatron_strings::labels::MSG_MUTE_LABEL;
use llamatron_strings::messages::MSG_LIVE_EDIT_NOT_HEARD;
use llamatron_strings::named;
use llamatron_strings::text::fill;

use crate::testing::constants::TEST_TRACK;
use crate::testing::{test_window, UiDescriptionReader};
use crate::window::input::UiClickCount;
use crate::window::keyboard_keys_tests::{on_filter_gauge, step_up};
use crate::window::tests::{choose, without_its_scales};

/// The window on the tests' set, its song playing from Arrange.
fn playing() -> UiDescriptionReader {
    let mut reader = UiDescriptionReader::new();
    reader.send(choose(Command::Play));
    assert!(reader.window().is_playing(), "Play plays the song");
    reader
}

/// How many scores the song's playing has made, the play's own and each rendering again.
fn scores_made(reader: &UiDescriptionReader) -> usize {
    reader.window().session.playback.transport().scores_made()
}

/// The window's ticks after the set has stayed unchanged for the settle.
fn tick_past_settle(reader: &mut UiDescriptionReader) {
    reader.tick();
    std::thread::sleep(LIVE_SETTLE);
    reader.tick();
}

/// A filter gauge stepped on the Instrument page while the song plays is sent to the song's sound at the next tick, as
/// the instrument now holds it, and the song is not rendered again, then or after the settle.
#[test]
fn a_sound_edit_while_the_song_plays_is_heard_at_the_next_tick_without_rendering_again() {
    let mut reader = on_filter_gauge(playing());
    let document = &reader.window().session.document;
    let track = track_named(document.song(), TEST_TRACK).expect("the tests' track");
    let sent = |reader: &UiDescriptionReader| {
        reader.window().session.playback.transport().sent_sound(track).cloned()
    };
    let before = sent(&reader);
    assert!(before.is_some(), "the track's sound is sent as the song plays");
    let scores = scores_made(&reader);
    step_up(&mut reader);
    reader.tick();
    let document = &reader.window().session.document;
    let instrument = document.song().track_instrument(track).expect("the track's instrument");
    let given = SetGiven::of(document.setlist(), instrument);
    let edited = synth_spec(instrument, given).expect("its sound");
    assert_eq!(sent(&reader), Some(edited), "the edited sound is sent at the next tick");
    assert_ne!(sent(&reader), before);
    tick_past_settle(&mut reader);
    assert_eq!(scores_made(&reader), scores, "the song is not rendered again");
    assert!(reader.window().is_playing(), "the song plays on");
}

/// An edit while the song plays that leaves it unable to be played into clips says on the status line, once the set
/// has settled, that it cannot be heard, with the plain reason, never the error's own form (3916 A).
#[test]
fn an_edit_that_cannot_be_heard_while_playing_says_the_plain_reason() {
    let mut window = test_window();
    window.perform(choose(Command::Play));
    assert!(window.is_playing(), "Play plays the song");
    let reason = without_its_scales(&mut window);
    window.tick();
    std::thread::sleep(LIVE_SETTLE);
    window.tick();
    let said = named(MSG_LIVE_EDIT_NOT_HEARD, &[(fill::PROBLEM, reason.as_str().into())]);
    assert_eq!(window.session.status().text, said);
}

/// The track's Mute stepped while the song plays, an edit of the music, is not taken at the next tick but once the set
/// has stayed unchanged for the settle, the song rendered again.
#[test]
fn a_music_edit_while_the_song_plays_is_heard_once_it_has_settled() {
    let mut reader = playing();
    assert!(reader.click(TEST_TRACK, UiClickCount::Double), "the track opens");
    assert!(reader.click(MSG_MUTE_LABEL, UiClickCount::Single), "the cursor goes to Mute");
    let scores = scores_made(&reader);
    reader.press(Key::Enter);
    reader.tick();
    assert_eq!(scores_made(&reader), scores, "not rendered again before the settle");
    tick_past_settle(&mut reader);
    assert_eq!(scores_made(&reader), scores + 1, "rendered again once settled");
}
