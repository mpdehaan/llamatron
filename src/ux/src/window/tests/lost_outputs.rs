// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Outputs that go away while the program runs: a sound output that goes stops what plays and is told, and the next play
//! opens another; and a MIDI device unplugged after it played is not opened again, so that the song plays through
//! another.

use llamatron_document::testing::test_names::{NOWHERE, OTHER};
use llamatron_model::commands::command::Command;
use llamatron_playback::realtime::backend::connect_test_ports;
use llamatron_session::set_session::SetSession;
use llamatron_strings::errors::{ERR_OUTPUT_LOST, ERR_OUTPUT_LOST_TITLE};

use super::choose;
use super::silent_tracks::{assert_told, play_first_track_through, set_playing_through};
use crate::testing::constants::TEST_TRACK;
use crate::testing::UiDescriptionReader;
use crate::window::UiWindow;

/// The sound output goes away while something plays: it stops, a dialog says so, and playing again plays.
fn assert_told_once_output_goes(reader: &mut UiDescriptionReader, play: Command) {
    reader.send(choose(play));
    assert!(reader.window().is_playing(), "{play:?} plays");
    reader.window().session.playback.lose_output();
    reader.tick();
    assert!(!reader.window().is_playing(), "{play:?} stops");
    assert_told(reader, ERR_OUTPUT_LOST_TITLE, &[ERR_OUTPUT_LOST]);
    reader.tick();
    assert!(!reader.is_subwindow_open(), "it is told once");
    reader.send(choose(play));
    assert!(reader.window().is_playing(), "{play:?} plays again");
}

#[test]
fn a_song_stops_and_a_dialog_says_the_sound_output_has_gone() {
    assert_told_once_output_goes(&mut UiDescriptionReader::new(), Command::Play);
}

#[test]
fn an_instrument_listened_to_stops_and_a_dialog_says_the_sound_output_has_gone() {
    let mut reader = UiDescriptionReader::new();
    assert!(reader.open_instrument(TEST_TRACK), "the track's Instrument page opens");
    assert_told_once_output_goes(&mut reader, Command::Listen);
}

/// The sound output goes away while nothing plays: no dialog opens, and a play opens another sender.
#[test]
fn a_sound_output_that_goes_while_nothing_plays_is_not_told() {
    let mut reader = UiDescriptionReader::new();
    reader.send(choose(Command::Play));
    reader.send(choose(Command::Stop));
    reader.window().session.playback.lose_output();
    reader.tick();
    assert!(!reader.is_subwindow_open());
    reader.send(choose(Command::Play));
    reader.tick();
    assert!(reader.window().is_playing() && !reader.is_subwindow_open(), "the song plays");
}

/// Play a song through a device, unplug it, choose another for its track and play again: the sender opens the other
/// alone, where it asked for the unplugged one too and nothing could play.
#[test]
fn a_song_plays_through_another_device_once_the_first_is_unplugged() {
    connect_test_ports(&[NOWHERE, OTHER]);
    let document = set_playing_through(NOWHERE);
    let mut reader = UiDescriptionReader::of(UiWindow::new(SetSession::new(document)));
    reader.send(choose(Command::Play));
    let is_open_on = |reader: &UiDescriptionReader, port: &str| {
        reader.window().session.playback.transport().is_open_on(port)
    };
    assert!(is_open_on(&reader, NOWHERE), "the song plays through its device");
    reader.send(choose(Command::Stop));
    connect_test_ports(&[OTHER]);
    let mut window = reader.into_window();
    play_first_track_through(&mut window.session.document, OTHER);
    let mut reader = UiDescriptionReader::of(window);
    reader.send(choose(Command::Play));
    assert!(reader.window().is_playing(), "the song plays again");
    assert!(is_open_on(&reader, OTHER));
    assert!(!is_open_on(&reader, NOWHERE), "the unplugged device is not opened again");
}
