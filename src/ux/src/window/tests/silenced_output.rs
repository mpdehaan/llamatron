// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A mix far too loud, which silences the output to protect ears and speakers: the status says so and that Ctrl+T
//! brings it back, Ctrl+T does, and a WAV export that would end silenced writes no file and says why.

use std::time::{Duration, Instant};

use llamatron_document::testing::test_names::NOWHERE;
use llamatron_exporters::constants::export_kinds::ExportKind;
use llamatron_model::commands::command::Command;
use llamatron_playback::realtime::backend::connect_test_ports;
use llamatron_session::input::key::Key;
use llamatron_session::set_session::SetSession;
use llamatron_strings::errors::{ERR_CANT_EXPORT_TITLE, ERR_WAV_SILENCED};
use llamatron_strings::messages::MSG_OUTPUT_SILENCED;
use llamatron_strings::synths::{MSG_MASTER_TAB, MSG_PART_TYPE_LABEL};

use super::exporting::{empty_folder, export_into, files_in, short_song_reader};
use super::silent_tracks::{assert_told, set_playing_through};
use crate::testing::constants::SILENCED_FOLDER;
use crate::testing::live_pages::open_first_mixer;
use crate::testing::UiDescriptionReader;
use crate::window::input::UiClickCount;
use crate::window::keyboard_keys_tests::{pressed, G};
use crate::window::tests::choose;
use crate::window::UiWindow;

/// The effect that makes a mix far too loud in every slot of a mixer, its slots from the last to the first, so that the
/// first gain the page shows is the low shelf's of the effect chosen last; and the gain's label.
const SHELVES: &str = "Shelf EQ";
const SLOTS_FROM_LAST: [&str; 4] = ["FX 4", "FX 3", "FX 2", "FX 1"];
const GAIN: &str = "Gain";
/// The key that steps a gain up, and how often it is pressed to reach the most.
const STEP_UP: Key = Key::Character(']');
const STEPS_TO_MOST: usize = 30;
const SILENCE_KEY: Key = Key::Control('t');
/// The longest a test waits for the output's guard, and how long between two looks.
const LONGEST_WAIT: Duration = Duration::from_secs(20);
const LOOK_EVERY: Duration = Duration::from_millis(20);
/// How often each test plays what is too loud, Ctrl+T after each.
const TIMES_PLAYED: usize = 2;

/// The window on a short song whose first mixer and master both lift their lows in every slot, far louder than a mix
/// should be.
fn far_too_loud() -> UiDescriptionReader {
    let mut reader = short_song_reader();
    open_first_mixer(&mut reader);
    lift_lows(&mut reader);
    assert!(reader.click(MSG_MASTER_TAB, UiClickCount::Single), "the master's page opens");
    lift_lows(&mut reader);
    reader
}

/// The window on the Instrument page of its song's first track.
fn on_first_tracks_instrument(mut reader: UiDescriptionReader) -> UiDescriptionReader {
    reader.send(choose(Command::BackToArrange));
    let track = reader.track_names().first().cloned().expect("the song has a track");
    assert!(reader.open_instrument(&track), "{track}'s Instrument page opens");
    reader
}

/// Lift the lows of the mixer shown as far as its slots can.
fn lift_lows(reader: &mut UiDescriptionReader) {
    for slot in SLOTS_FROM_LAST {
        let kind = reader.field_place(Some(slot), MSG_PART_TYPE_LABEL);
        assert!(reader.click_place(&kind, UiClickCount::Single), "{slot} is shown");
        assert!(reader.click_subwindow_row(SHELVES), "{slot} offers {SHELVES}");
        assert!(reader.click(GAIN, UiClickCount::Single), "{slot} shows its {GAIN}");
        for _ in 0..STEPS_TO_MOST {
            reader.press(STEP_UP);
        }
    }
}

/// What the status says.
fn status(reader: &UiDescriptionReader) -> &str {
    &reader.window().session.status().text
}

/// Something played silences the output twice, the window ticking as the program does while it runs: each time the
/// status says why and what brings the sound back, and Ctrl+T does, or the second time would have nothing to silence.
fn assert_silences_until_ctrl_t(
    reader: &mut UiDescriptionReader,
    play: impl Fn(&mut UiDescriptionReader),
) {
    for _ in 0..TIMES_PLAYED {
        play(reader);
        let began = Instant::now();
        while status(reader) != MSG_OUTPUT_SILENCED {
            assert!(began.elapsed() < LONGEST_WAIT, "the status says {:?}", status(reader));
            std::thread::sleep(LOOK_EVERY);
            reader.tick();
        }
        reader.press(SILENCE_KEY);
        assert!(!reader.window().is_playing(), "Ctrl+T stops what plays");
        assert_ne!(status(reader), MSG_OUTPUT_SILENCED);
    }
}

#[test]
fn a_song_far_too_loud_says_it_silenced_the_output_and_ctrl_t_brings_it_back() {
    let mut reader = far_too_loud();
    assert_silences_until_ctrl_t(&mut reader, |reader| {
        reader.send(choose(Command::Play));
        assert!(reader.window().is_playing(), "Play plays the song");
    });
}

#[test]
fn an_instrument_listened_to_far_too_loud_says_it_silenced_the_output_and_ctrl_t_brings_it_back() {
    let mut reader = on_first_tracks_instrument(far_too_loud());
    assert_silences_until_ctrl_t(&mut reader, |reader| {
        reader.send(choose(Command::Listen));
        assert!(reader.window().is_playing(), "Listen plays the instrument");
    });
}

#[test]
fn a_midi_keyboards_key_far_too_loud_says_it_silenced_the_output_and_ctrl_t_brings_it_back() {
    let mut reader = on_first_tracks_instrument(far_too_loud());
    assert_silences_until_ctrl_t(&mut reader, |reader| reader.take_midi_key(pressed(G)));
}

/// Ctrl+T opens a device an instrument plays through where nothing has played yet, so that the notes it still sounds
/// from before end, as the status says.
#[test]
fn ctrl_t_reaches_a_device_nothing_has_played_through_yet() {
    connect_test_ports(&[NOWHERE]);
    let document = set_playing_through(NOWHERE);
    let mut reader = UiDescriptionReader::of(UiWindow::new(SetSession::new(document)));
    reader.press(SILENCE_KEY);
    assert_eq!(status(&reader), "silenced 1 channels on 1 devices");
    assert!(reader.window().session.playback.transport().is_open_on(NOWHERE));
}

/// A WAV export whose sound ends silenced is refused, saying why, and writes nothing.
#[test]
fn a_wav_export_of_a_mix_far_too_loud_writes_no_file_and_says_why() {
    let kind = ExportKind::Wav;
    let folder = empty_folder(SILENCED_FOLDER, kind);
    let mut reader = far_too_loud();
    export_into(&mut reader, kind, &folder);
    assert_told(&mut reader, ERR_CANT_EXPORT_TITLE, &[ERR_WAV_SILENCED]);
    assert!(files_in(&folder).is_empty(), "nothing is written");
}
