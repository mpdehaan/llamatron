// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The sound output that the window Global chooses: what is played next comes out of it, what plays stops first, and it
//! is chosen again the next time the program starts; while it is not connected, the computer's default output plays and
//! the status says so, until it is back.

use std::path::{Path, PathBuf};

use llamatron_document::global_file::GlobalFile;
use llamatron_midi::NOTE_ON;
use llamatron_model::commands::command::Command;
use llamatron_model::objects::computer_devices::AUDIO_OUTPUTS;
use llamatron_model::objects::global::audio_output::BUFFER_SIZES;
use llamatron_playback::realtime::keyboard::KeyMessage;
use llamatron_playback::realtime::sound_devices::{connect_test_outputs, connected_outputs};
use llamatron_session::input::key::Key;
use llamatron_session::navigation::focus::Focus;
use llamatron_strings::errors::ERR_CANT_PLAY_TITLE;
use llamatron_strings::labels::{
    MSG_AUDIO_OUTPUT_HEADING, MSG_AUDIO_TAB, MSG_BUFFER_LABEL, MSG_NOT_CONNECTED,
    MSG_OUTPUTS_LABEL, MSG_SYSTEM_DEFAULT_OUTPUT,
};
use llamatron_strings::synths::MSG_DEVICE_LABEL;

use super::choose;
use super::set_page::saved_path;
use super::silent_tracks::assert_told;
use crate::testing::constants::TEST_TRACK;
use crate::testing::{test_window, UiDescriptionReader};
use crate::window::input::UiClickCount;

/// The computer's default output and another, by their names, each with how many outputs it has.
const SPEAKERS: (&str, usize) = ("Speakers", 2);
const INTERFACE: (&str, usize) = ("Interface", 4);
/// The interface with its first two outputs alone.
const INTERFACE_WITH_TWO: (&str, usize) = ("Interface", 2);
/// Another device, which can be connected twice; the two as Device lists them; and what the status says while the second
/// is not connected.
const USB_AUDIO: (&str, usize) = ("USB Audio", 2);
const FIRST_USB_AUDIO: &str = "USB Audio (1)";
const SECOND_USB_AUDIO: &str = "USB Audio (2)";
const SECOND_USB_AUDIO_MISSING_TOLD: &str =
    "Audio output is not connected: USB Audio (2). Playing through the system default.";
/// The first and the second pair of a device's outputs, as Outputs shows them, and the second as a sender counts it.
const FIRST_PAIR: &str = "1 & 2";
const SECOND_PAIR: &str = "3 & 4";
const SECOND_PAIR_PLACE: usize = 1;
const SECOND_PAIR_MISSING: &str = "3 & 4 (not connected)";
/// What the status says while the interface, or its second pair of outputs, is not connected.
const INTERFACE_MISSING_TOLD: &str =
    "Audio output is not connected: Interface. Playing through the system default.";
const SECOND_PAIR_MISSING_TOLD: &str =
    "Outputs 3 & 4 are not connected: Interface. Choose others in the global settings.";
/// The key that loops what Arrange's cursor is on.
const LOOP_KEY: Key = Key::Character('l');
/// A key of a MIDI keyboard on its first channel, pressed.
const PRESSED_KEY: [u8; 3] = [NOTE_ON, 60, 90];

/// The global settings' file of a test, none there yet, with these sound outputs connected.
fn fresh_settings(name: &str) -> PathBuf {
    connect_test_outputs(&[SPEAKERS, INTERFACE]);
    AUDIO_OUTPUTS.list_with(connected_outputs);
    let file = saved_path(name);
    // An earlier run of the test may have left it.
    let _ = std::fs::remove_file(&file);
    file
}

/// The window as the program starts it under the global settings of a file.
fn start(settings: &Path) -> UiDescriptionReader {
    let mut window = test_window();
    window.session.use_global_file(GlobalFile::open(settings));
    UiDescriptionReader::of(window)
}

/// Show the window Global's Audio tab, on which the gear opens it, and closes it where it is shown.
fn show_audio_settings(reader: &mut UiDescriptionReader) {
    if reader.chosen_tab() != Some(MSG_AUDIO_TAB) {
        reader.send(choose(Command::GlobalSettings));
    }
}

/// Open the picker of a field of the Audio tab.
fn open_picker(reader: &mut UiDescriptionReader, label: &str) {
    show_audio_settings(reader);
    let place = reader.field_place(Some(MSG_AUDIO_OUTPUT_HEADING), label);
    assert!(reader.click_place(&place, UiClickCount::Double), "{label} opens its picker");
}

/// Choose a row of the picker that a field of the Audio tab opens.
fn choose_audio_setting(reader: &mut UiDescriptionReader, label: &str, row: &str) {
    open_picker(reader, label);
    assert!(reader.click_subwindow_row(row), "{label} offers {row}: {:?}", reader.subwindow_rows());
}

/// The value that a field of the Audio Output group shows.
fn shown(reader: &mut UiDescriptionReader, label: &str) -> String {
    show_audio_settings(reader);
    reader.value(label).expect("the Audio tab shows the field").to_string()
}

/// Play the song: the name of the device it comes out of, none the computer's default, and the pair of its outputs from
/// 0.
fn play(reader: &mut UiDescriptionReader) -> (Option<String>, usize) {
    reader.send(choose(Command::Play));
    assert!(reader.window().is_playing(), "the song plays");
    let played = reader.window().session.playback.transport().played_output();
    let played = played.expect("a sound output plays");
    (played.device.as_ref().map(|device| device.name.clone()), played.pair)
}

/// The place, among the outputs a test connected, of the device that the song playing comes out of.
fn played_place(reader: &mut UiDescriptionReader) -> Option<usize> {
    let played = reader.window().session.playback.transport().played_output()?;
    let device = played.device.as_ref()?;
    connected_outputs().iter().position(|output| output.id == device.id)
}

fn status(reader: &UiDescriptionReader) -> Option<&str> {
    reader.status().map(|status| status.text.as_str())
}

fn on_interface(pair: usize) -> (Option<String>, usize) {
    (Some(INTERFACE.0.to_string()), pair)
}

/// The window Global's Audio Output starts on the system default and its outputs 1 & 2, which play; a device chosen
/// stops the song, and the next play comes out of it, then out of the outputs chosen; the next start has both chosen.
#[test]
fn the_output_chosen_in_the_window_global_plays_next_and_at_the_next_start() {
    let settings = fresh_settings("audio_output_chosen.yml");
    let mut reader = start(&settings);
    assert_eq!(shown(&mut reader, MSG_DEVICE_LABEL), MSG_SYSTEM_DEFAULT_OUTPUT);
    assert_eq!(shown(&mut reader, MSG_OUTPUTS_LABEL), FIRST_PAIR);
    assert_eq!(play(&mut reader), (None, 0), "the computer's default plays");

    choose_audio_setting(&mut reader, MSG_DEVICE_LABEL, INTERFACE.0);
    assert!(!reader.window().is_playing(), "the song stops");
    assert_eq!(shown(&mut reader, MSG_DEVICE_LABEL), INTERFACE.0);
    assert_eq!(play(&mut reader), on_interface(0));

    choose_audio_setting(&mut reader, MSG_OUTPUTS_LABEL, SECOND_PAIR);
    assert!(!reader.window().is_playing(), "the song stops");
    assert_eq!(play(&mut reader), on_interface(SECOND_PAIR_PLACE));
    assert!(!reader.window().session.document.is_dirty(), "the set has no unsaved changes");

    let mut next = start(&settings);
    assert_eq!(shown(&mut next, MSG_DEVICE_LABEL), INTERFACE.0);
    assert_eq!(shown(&mut next, MSG_OUTPUTS_LABEL), SECOND_PAIR);
    assert_eq!(play(&mut next), on_interface(SECOND_PAIR_PLACE));
}

/// Buffer starts at 256; another size chosen stops the song and leaves the output as it was, the next Play plays, and
/// the next start has it chosen.
#[test]
fn the_buffer_chosen_in_the_window_global_stops_the_song_and_is_there_at_the_next_start() {
    let settings = fresh_settings("audio_output_buffer.yml");
    let [_, starting, _, largest] = BUFFER_SIZES.map(|size| size.to_string());
    let mut reader = start(&settings);
    assert_eq!(shown(&mut reader, MSG_BUFFER_LABEL), starting);
    assert_eq!(play(&mut reader), (None, 0));
    choose_audio_setting(&mut reader, MSG_BUFFER_LABEL, &largest);
    assert!(!reader.window().is_playing(), "the song stops");
    assert_eq!(play(&mut reader), (None, 0));
    let mut next = start(&settings);
    assert_eq!(shown(&mut next, MSG_BUFFER_LABEL), largest);
}

/// Two devices of one name are listed with their numbers, and the second, once chosen, is the one that the next Play comes
/// out of, also after a restart; while it is unplugged it is not connected, though the first still is.
#[test]
fn two_devices_of_one_name_are_numbered_and_the_second_can_be_chosen() {
    let settings = fresh_settings("audio_output_same_name.yml");
    connect_test_outputs(&[SPEAKERS, USB_AUDIO, USB_AUDIO]);
    let second = 2;
    let mut reader = start(&settings);
    open_picker(&mut reader, MSG_DEVICE_LABEL);
    let listed = [MSG_SYSTEM_DEFAULT_OUTPUT, SPEAKERS.0, FIRST_USB_AUDIO, SECOND_USB_AUDIO];
    assert_eq!(reader.subwindow_rows(), listed);
    assert!(reader.click_subwindow_row(SECOND_USB_AUDIO), "the second is chosen");
    assert_eq!(shown(&mut reader, MSG_DEVICE_LABEL), SECOND_USB_AUDIO);
    assert_eq!(play(&mut reader), (Some(SECOND_USB_AUDIO.to_string()), 0));
    assert_eq!(played_place(&mut reader), Some(second));

    let mut next = start(&settings);
    assert_eq!(shown(&mut next, MSG_DEVICE_LABEL), SECOND_USB_AUDIO);
    play(&mut next);
    assert_eq!(played_place(&mut next), Some(second));

    connect_test_outputs(&[SPEAKERS, USB_AUDIO]);
    let mut unplugged = start(&settings);
    assert_eq!(shown(&mut unplugged, MSG_DEVICE_LABEL), MSG_NOT_CONNECTED);
    assert_eq!(play(&mut unplugged), (None, 0));
    assert_eq!(status(&unplugged), Some(SECOND_USB_AUDIO_MISSING_TOLD));
}

/// A device chosen while it was the only one of its name still plays once another of the name is connected after it:
/// Device shows it with its number, and its picker opens on it.
#[test]
fn a_device_chosen_before_another_of_its_name_was_connected_still_plays() {
    let settings = fresh_settings("audio_output_second_connected.yml");
    connect_test_outputs(&[SPEAKERS, USB_AUDIO]);
    let first = 1;
    let mut reader = start(&settings);
    choose_audio_setting(&mut reader, MSG_DEVICE_LABEL, USB_AUDIO.0);
    assert_eq!(shown(&mut reader, MSG_DEVICE_LABEL), USB_AUDIO.0);

    connect_test_outputs(&[SPEAKERS, USB_AUDIO, USB_AUDIO]);
    let mut next = start(&settings);
    assert_eq!(shown(&mut next, MSG_DEVICE_LABEL), FIRST_USB_AUDIO);
    play(&mut next);
    assert_eq!(played_place(&mut next), Some(first));
    open_picker(&mut next, MSG_DEVICE_LABEL);
    assert_eq!(next.list_cursor().as_deref(), Some(FIRST_USB_AUDIO));
}

/// With the device chosen unplugged, the program starts, Device shows it as not connected, and Play is heard through the
/// system default, as the status says; once the device is back, the next Play comes out of it.
#[test]
fn a_missing_device_plays_the_system_default_and_says_so_until_it_is_back() {
    let settings = fresh_settings("audio_output_missing.yml");
    choose_audio_setting(&mut start(&settings), MSG_DEVICE_LABEL, INTERFACE.0);
    connect_test_outputs(&[SPEAKERS]);
    let mut reader = start(&settings);
    assert_eq!(shown(&mut reader, MSG_DEVICE_LABEL), MSG_NOT_CONNECTED);
    assert_eq!(play(&mut reader), (None, 0));
    assert_eq!(status(&reader), Some(INTERFACE_MISSING_TOLD));
    reader.send(choose(Command::Stop));

    connect_test_outputs(&[SPEAKERS, INTERFACE]);
    assert_eq!(play(&mut reader), on_interface(0), "nothing is chosen again");
    assert_ne!(status(&reader), Some(INTERFACE_MISSING_TOLD));
}

/// A device unplugged while the song plays stops it; the next Play is heard through the system default, and another
/// device can be chosen.
#[test]
fn a_device_unplugged_while_it_plays_leaves_the_system_default_to_play() {
    let settings = fresh_settings("audio_output_unplugged.yml");
    let mut reader = start(&settings);
    choose_audio_setting(&mut reader, MSG_DEVICE_LABEL, INTERFACE.0);
    play(&mut reader);
    connect_test_outputs(&[SPEAKERS]);
    reader.window().session.playback.lose_output();
    reader.tick();
    assert!(!reader.window().is_playing(), "the song stops");
    reader.press(Key::Escape);
    assert_eq!(play(&mut reader), (None, 0));
    assert_eq!(status(&reader), Some(INTERFACE_MISSING_TOLD));
    choose_audio_setting(&mut reader, MSG_DEVICE_LABEL, SPEAKERS.0);
    assert_eq!(play(&mut reader), (Some(SPEAKERS.0.to_string()), 0));
}

/// Loop, Listen and a MIDI keyboard's key are heard through the output chosen as the song is, and say where it is
/// missing.
#[test]
fn loop_listen_and_a_midi_key_say_that_the_output_chosen_is_missing() {
    let settings = fresh_settings("audio_output_listen.yml");
    choose_audio_setting(&mut start(&settings), MSG_DEVICE_LABEL, INTERFACE.0);
    connect_test_outputs(&[SPEAKERS]);

    let mut looping = start(&settings);
    looping.press(Key::Home);
    assert_eq!(looping.cursor(), Some(Focus::Corner), "the cursor is on the whole song");
    looping.press(LOOP_KEY);
    assert!(looping.window().is_playing(), "the loop plays");
    assert_eq!(status(&looping), Some(INTERFACE_MISSING_TOLD));

    let mut listening = start(&settings);
    assert!(listening.open_instrument(TEST_TRACK), "the track's Instrument page opens");
    listening.send(choose(Command::Listen));
    assert_eq!(status(&listening), Some(INTERFACE_MISSING_TOLD));

    let mut pressing = start(&settings);
    pressing.send(choose(Command::GlobalSettings));
    pressing.take_midi_key(KeyMessage::from_bytes(&PRESSED_KEY).expect("a key pressed"));
    pressing.read();
    assert_eq!(status(&pressing), Some(INTERFACE_MISSING_TOLD));
}

/// A device that no longer has the outputs chosen plays nothing, a dialog saying why, a MIDI keyboard's key saying it on
/// the status line and Outputs showing the ones chosen as not connected, until the device has them again.
#[test]
fn outputs_that_the_device_lacks_play_nothing_and_a_dialog_says_why() {
    let settings = fresh_settings("audio_output_pair_missing.yml");
    let mut reader = start(&settings);
    choose_audio_setting(&mut reader, MSG_DEVICE_LABEL, INTERFACE.0);
    choose_audio_setting(&mut reader, MSG_OUTPUTS_LABEL, SECOND_PAIR);
    connect_test_outputs(&[SPEAKERS, INTERFACE_WITH_TWO]);
    let mut reader = start(&settings);
    assert_eq!(shown(&mut reader, MSG_OUTPUTS_LABEL), SECOND_PAIR_MISSING);
    reader.take_midi_key(KeyMessage::from_bytes(&PRESSED_KEY).expect("a key pressed"));
    reader.read();
    assert_eq!(status(&reader), Some(SECOND_PAIR_MISSING_TOLD));
    reader.press(Key::Escape);
    reader.send(choose(Command::Play));
    assert!(!reader.window().is_playing(), "nothing plays");
    assert_told(&mut reader, ERR_CANT_PLAY_TITLE, &[SECOND_PAIR_MISSING_TOLD]);
    connect_test_outputs(&[SPEAKERS, INTERFACE]);
    assert_eq!(play(&mut reader), on_interface(SECOND_PAIR_PLACE));
}
