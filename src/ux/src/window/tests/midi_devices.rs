// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The computer's MIDI devices as a person sets them up from a track's Instrument page: New and Edit beside Device open
//! a dialog, whose Save adds or changes a device that every set can choose, and whose Delete takes it away; what the page
//! shows of a device with an audio input and of one that is not set up.

use std::fmt::Display;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use llamatron_document::global_file::GlobalFile;
use llamatron_document::Document;
use llamatron_model::commands::availability::Availability;
use llamatron_model::commands::command::Command;
use llamatron_model::objects::computer_devices::{AUDIO_INPUTS, MIDI_OUTPUTS};
use llamatron_playback::realtime::backend::{connect_test_ports, output_port_names};
use llamatron_playback::realtime::sound_devices::{connect_test_inputs, connected_inputs};
use llamatron_playback::stand_in::{self, StandInInput, StandInSynth};
use llamatron_session::input::key::Key;
use llamatron_strings::labels::MSG_MIDI_ENGINE;
use llamatron_strings::midi_devices::{
    MSG_AUDIO_INPUT_LABEL, MSG_EDIT_DEVICE_TITLE, MSG_FIRST_INPUT_LABEL, MSG_GAIN_LABEL,
    MSG_INPUTS_LABEL, MSG_MEASURING, MSG_MIDI_CHANNEL_LABEL, MSG_MIDI_DEVICE_LABEL,
    MSG_NEW_DEVICE_TITLE, MSG_NOTHING_HEARD,
};
use llamatron_strings::synths::{MSG_DEVICE_LABEL, MSG_ENGINE_LABEL, MSG_LATENCY_LABEL};
use llamatron_strings::text::labels::MSG_NAME_LABEL;

use super::choose;
use super::effect_slots::{choose_effect, every_effect};
use super::presets::choose_in;
use super::set_page::saved_path;
use super::silent_tracks::copy_song;
use crate::testing::constants::{
    KIT_TRACK, MATRIX_TRACK, NEW_SONG, TEST_SET, TEST_TRACK, UNDO_KEY,
};
use crate::testing::{test_window, window_on, UiDescriptionReader};
use crate::window::input::UiClickCount;
use crate::window::UiWindow;

pub(super) const BASS_SYNTH: &str = "Bass synth";
const LEAD_SYNTH: &str = "Lead synth";
pub(super) const PORT: &str = "USB MIDI Port 1";
const OTHER_PORT: &str = "USB MIDI Port 2";
/// An interface and how many inputs it has.
pub(super) const INTERFACE: (&str, usize) = ("Interface", 4);
const NONE: &str = "(none)";
const NOT_SET_UP: &str = "Bass synth (not set up)";
/// The answers under the dialog of a new device, and under that of one that is there already.
const NEW_ANSWERS: [Command; 2] = [Command::Yes, Command::No];
const EDIT_ANSWERS: [Command; 3] = [Command::Yes, Command::DeleteEdited, Command::No];
pub(super) const REVERB: &str = "Reverb 1";
/// What is between the parts of a test's path, the last of which is its name.
const PATH_SEPARATOR: &str = "::";
/// The files of the program's settings and of the devices, in one folder.
const SETTINGS_FILE: &str = "settings.yml";
const DEVICES_FILE: &str = "devices.yml";
/// How long a test waits for a measurement to end or for a picture to arrive, many times longer than either takes.
const LONGEST_WAIT: Duration = Duration::from_secs(60);

/// The running test's own folder for the files of the program's settings and devices, empty, on a computer with two MIDI
/// ports and an interface.
pub(super) fn fresh_folder() -> PathBuf {
    connect_test_ports(&[PORT, OTHER_PORT]);
    connect_test_inputs(&[INTERFACE]);
    MIDI_OUTPUTS.list_with(output_port_names);
    AUDIO_INPUTS.list_with(connected_inputs);
    let thread = std::thread::current();
    let test = thread.name().and_then(|name| name.rsplit(PATH_SEPARATOR).next());
    let folder = saved_path(test.expect("a test runs on a thread of its name"));
    // An earlier run of the test may have left it.
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).expect("the test's folder is made");
    folder
}

/// A window as the program starts it with a folder's files.
pub(super) fn start_window(mut window: UiWindow, folder: &Path) -> UiDescriptionReader {
    window.session.use_global_file(GlobalFile::open(&folder.join(SETTINGS_FILE)));
    UiDescriptionReader::of(window)
}

/// The window as the program starts it with a folder's files, on the tests' set.
fn start(folder: &Path) -> UiDescriptionReader {
    start_window(test_window(), folder)
}

/// A track's Instrument page with MIDI chosen as its Engine.
pub(super) fn open_midi_page(reader: &mut UiDescriptionReader, track: &str) {
    reader.send(choose(Command::BackToArrange));
    assert!(reader.open_instrument(track), "{track}'s Instrument page opens");
    choose_in(reader, MSG_ENGINE_LABEL, MSG_MIDI_ENGINE);
}

/// A choice made in the list of a field of the dialog.
pub(super) fn choose_in_dialog(reader: &mut UiDescriptionReader, label: &str, choice: &str) {
    assert!(reader.click_dialog_field(label, UiClickCount::Double), "{label} is in the dialog");
    assert!(reader.click_subwindow_row(choice), "{label} lists {choice}");
}

/// A text or a number typed in a field of the dialog.
pub(super) fn type_in_dialog(reader: &mut UiDescriptionReader, label: &str, value: impl Display) {
    assert!(reader.click_dialog_field(label, UiClickCount::Double), "{label} is in the dialog");
    assert!(reader.type_in_box(&value.to_string()), "{label} is typed in a box");
    reader.press(Key::Enter);
}

fn dialog_value(reader: &UiDescriptionReader, label: &str) -> String {
    reader.dialog_field(label).expect("the dialog has the field").value_text.clone()
}

/// A button beside Device clicked.
pub(super) fn click_beside_device(reader: &mut UiDescriptionReader, command: Command) {
    let button = reader.field_button(command).expect("the button is beside Device");
    assert!(reader.click_field_button(&button));
}

/// A device made by New on the page shown, by its name, on the first port.
fn make_device(reader: &mut UiDescriptionReader, name: &str) {
    click_beside_device(reader, Command::NewDevice);
    type_in_dialog(reader, MSG_NAME_LABEL, name);
    choose_in_dialog(reader, MSG_MIDI_DEVICE_LABEL, PORT);
    reader.send(choose(Command::Yes));
    assert!(!reader.is_subwindow_open(), "{:?}", reader.status());
}

fn shown_device(reader: &UiDescriptionReader) -> Option<String> {
    reader.value_above_tabs(MSG_DEVICE_LABEL).map(str::to_string)
}

/// The devices that Device lists on the page shown, the list closed again.
fn listed_devices(reader: &mut UiDescriptionReader) -> Vec<String> {
    assert!(reader.click(MSG_DEVICE_LABEL, UiClickCount::Single));
    let listed = reader.subwindow_rows();
    reader.press(Key::Escape);
    listed
}

fn status(reader: &UiDescriptionReader) -> String {
    reader.status().map(|status| status.text.clone()).unwrap_or_default()
}

/// On a track with Engine MIDI, New opens the dialog; Save adds the device to every set's Device list, there also at the
/// program's next start, and selects it.
#[test]
fn new_adds_a_device_to_every_sets_list_and_selects_it() {
    let folder = fresh_folder();
    let mut reader = start(&folder);
    open_midi_page(&mut reader, TEST_TRACK);
    click_beside_device(&mut reader, Command::NewDevice);
    assert_eq!(reader.subwindow_title(), Some(MSG_NEW_DEVICE_TITLE));
    assert_eq!(reader.subwindow_actions(), NEW_ANSWERS);
    reader.send(choose(Command::No));
    assert_eq!(listed_devices(&mut reader), [NONE], "Cancel adds none");
    make_device(&mut reader, BASS_SYNTH);
    assert_eq!(shown_device(&reader).as_deref(), Some(BASS_SYNTH), "it is selected");

    let mut next = start(&folder);
    open_midi_page(&mut next, KIT_TRACK);
    assert_eq!(shown_device(&next).as_deref(), Some(NONE));
    assert_eq!(listed_devices(&mut next), [NONE, BASS_SYNTH]);
}

/// Each setting of the dialog is there again when Edit opens it, in its group.
#[test]
fn edit_shows_what_was_saved_with_midi_and_audio_apart() {
    let (channel, latency, gain) = (3, 12, -6);
    let mut reader = start(&fresh_folder());
    open_midi_page(&mut reader, TEST_TRACK);
    make_device(&mut reader, BASS_SYNTH);
    click_beside_device(&mut reader, Command::EditDevice);
    assert_eq!(reader.subwindow_title(), Some(MSG_EDIT_DEVICE_TITLE));
    assert_eq!(reader.subwindow_actions(), EDIT_ANSWERS);
    assert_eq!(dialog_value(&reader, MSG_AUDIO_INPUT_LABEL), NONE);
    choose_in_dialog(&mut reader, MSG_MIDI_DEVICE_LABEL, OTHER_PORT);
    type_in_dialog(&mut reader, MSG_MIDI_CHANNEL_LABEL, channel);
    type_in_dialog(&mut reader, MSG_LATENCY_LABEL, latency);
    choose_in_dialog(&mut reader, MSG_AUDIO_INPUT_LABEL, INTERFACE.0);
    choose_in_dialog(&mut reader, MSG_INPUTS_LABEL, "Stereo");
    choose_in_dialog(&mut reader, MSG_FIRST_INPUT_LABEL, "3 & 4");
    type_in_dialog(&mut reader, MSG_GAIN_LABEL, gain);
    reader.send(choose(Command::Yes));
    click_beside_device(&mut reader, Command::EditDevice);
    let shown = [
        (MSG_NAME_LABEL, BASS_SYNTH.to_string()),
        (MSG_MIDI_DEVICE_LABEL, OTHER_PORT.to_string()),
        (MSG_MIDI_CHANNEL_LABEL, channel.to_string()),
        (MSG_LATENCY_LABEL, format!("{latency} ms")),
        (MSG_AUDIO_INPUT_LABEL, INTERFACE.0.to_string()),
        (MSG_INPUTS_LABEL, "Stereo".to_string()),
        (MSG_FIRST_INPUT_LABEL, "3 & 4".to_string()),
        (MSG_GAIN_LABEL, format!("{gain} dB")),
    ];
    for (label, value) in shown {
        assert_eq!(dialog_value(&reader, label), value, "{label}");
    }
    let heading = |label: &str| {
        reader.dialog_field(label).expect("the dialog has the field").heading_above.clone()
    };
    assert_eq!(heading(MSG_MIDI_DEVICE_LABEL).as_deref(), Some("MIDI"));
    assert_eq!(heading(MSG_AUDIO_INPUT_LABEL).as_deref(), Some("AUDIO"));
}

/// The rate the interface plugged in runs at.
const INTERFACE_RATE: f64 = 44_100.0;

/// The interface plugged in, with a synth on its first input that listens to the first port and sounds so many
/// milliseconds after its note, or with no synth.
pub(super) fn plug_in_interface(synth_milliseconds: Option<i64>) {
    let synth = synth_milliseconds.map(|milliseconds| StandInSynth {
        port: PORT.to_string(),
        channel: 0,
        input: 0,
        latency: Duration::from_millis(milliseconds.unsigned_abs()).as_secs_f64(),
    });
    let interface = StandInInput {
        id: connected_inputs().first().expect("the interface").id.clone(),
        inputs: INTERFACE.1,
        rate: INTERFACE_RATE,
        speed: 1.0,
        synths: synth.into_iter().collect(),
    };
    stand_in::connect(vec![interface]);
}

/// Whether the dialog's Measure can be pressed.
fn can_measure(reader: &UiDescriptionReader) -> bool {
    let measure = reader.dialog_field_button(Command::MeasureLatency);
    let (_, button) = measure.expect("Measure is in the dialog");
    button.availability == Availability::Enabled
}

/// The window's ticks until its status says something else than that it measures.
pub(super) fn wait_for_measurement(reader: &mut UiDescriptionReader) {
    assert_eq!(status(reader), MSG_MEASURING);
    let started = Instant::now();
    while status(reader) == MSG_MEASURING {
        assert!(started.elapsed() < LONGEST_WAIT, "the measurement ends");
        reader.tick_frame();
    }
}

/// The latency the dialog shows, in milliseconds.
fn shown_latency(reader: &UiDescriptionReader) -> i64 {
    let shown = dialog_value(reader, MSG_LATENCY_LABEL);
    let milliseconds = shown.strip_suffix(" ms").and_then(|number| number.parse().ok());
    milliseconds.expect("Latency shows milliseconds")
}

/// Measure, clicked or reached by the keys, plays short notes on the synth and fills in Latency with how long after them
/// the synth is heard: as much longer as the synth itself takes longer.
#[test]
fn measure_fills_in_how_long_after_its_notes_the_synth_is_heard() {
    let (quick, slow, rounding) = (12, 42, 1);
    let mut reader = start(&fresh_folder());
    plug_in_interface(Some(quick));
    open_midi_page(&mut reader, TEST_TRACK);
    click_beside_device(&mut reader, Command::NewDevice);
    choose_in_dialog(&mut reader, MSG_MIDI_DEVICE_LABEL, PORT);
    choose_in_dialog(&mut reader, MSG_AUDIO_INPUT_LABEL, INTERFACE.0);
    assert!(can_measure(&reader));
    assert!(reader.click_dialog_field_button(Command::MeasureLatency));
    wait_for_measurement(&mut reader);
    let measured = shown_latency(&reader);
    assert!(measured >= quick, "{measured} ms, {}", status(&reader));

    plug_in_interface(Some(slow));
    assert!(reader.click_dialog_field(MSG_LATENCY_LABEL, UiClickCount::Single));
    reader.press(Key::Down);
    reader.press(Key::Enter);
    wait_for_measurement(&mut reader);
    let longer = shown_latency(&reader) - measured;
    assert!((longer - (slow - quick)).abs() <= rounding, "{longer} ms longer");
    reader.send(choose(Command::Yes));
    assert!(!reader.is_subwindow_open(), "the dialog is saved as any other");
}

/// Where Measure hears nothing, it says so and Latency stays as it was.
#[test]
fn measure_that_hears_nothing_says_so_and_changes_nothing() {
    let mut reader = start(&fresh_folder());
    plug_in_interface(None);
    open_midi_page(&mut reader, TEST_TRACK);
    click_beside_device(&mut reader, Command::NewDevice);
    choose_in_dialog(&mut reader, MSG_MIDI_DEVICE_LABEL, PORT);
    choose_in_dialog(&mut reader, MSG_AUDIO_INPUT_LABEL, INTERFACE.0);
    let typed = 7;
    type_in_dialog(&mut reader, MSG_LATENCY_LABEL, typed);
    assert!(reader.click_dialog_field_button(Command::MeasureLatency));
    wait_for_measurement(&mut reader);
    assert_eq!(status(&reader), MSG_NOTHING_HEARD);
    assert_eq!(shown_latency(&reader), typed);
}

/// With Audio input None, Measure cannot be pressed, and the keys pass it by.
#[test]
fn measure_cannot_be_pressed_without_an_audio_input() {
    let mut reader = start(&fresh_folder());
    open_midi_page(&mut reader, TEST_TRACK);
    click_beside_device(&mut reader, Command::NewDevice);
    choose_in_dialog(&mut reader, MSG_MIDI_DEVICE_LABEL, PORT);
    assert!(!can_measure(&reader));
    reader.click_dialog_field_button(Command::MeasureLatency);
    assert_ne!(status(&reader), MSG_MEASURING);
    assert!(reader.click_dialog_field(MSG_LATENCY_LABEL, UiClickCount::Single));
    reader.press(Key::Down);
    reader.press(Key::Enter);
    assert!(reader.click_subwindow_row(INTERFACE.0), "the list of Audio input is open");
}

/// With an audio input the track's page has the four effect slots, one of which takes an effect and shows its picture;
/// with none it has no slot.
#[test]
fn a_device_with_an_audio_input_has_effect_slots_on_its_tracks_page() {
    let mut reader = start(&fresh_folder());
    open_midi_page(&mut reader, TEST_TRACK);
    make_device(&mut reader, BASS_SYNTH);
    assert!(every_effect(&reader).is_empty(), "no effects without an audio input");
    click_beside_device(&mut reader, Command::EditDevice);
    choose_in_dialog(&mut reader, MSG_AUDIO_INPUT_LABEL, INTERFACE.0);
    reader.send(choose(Command::Yes));
    let slots = 4;
    assert_eq!(every_effect(&reader).len(), slots);
    let first = 1;
    choose_effect(&mut reader, first, REVERB);
    assert_eq!(every_effect(&reader).first().map(String::as_str), Some(REVERB));
    wait_for_a_picture(&mut reader);
}

/// The window's ticks until a part of the instrument shows a picture. The page never comes to rest here, since the synth
/// is heard while nothing plays.
fn wait_for_a_picture(reader: &mut UiDescriptionReader) {
    let started = Instant::now();
    while reader.part_pictures().values().all(|shown| shown.pictures().is_empty()) {
        assert!(started.elapsed() < LONGEST_WAIT, "the effect shows its picture");
        reader.tick_frame();
    }
}

/// A device that one track plays through is refused to another, naming the track, and the other track's Device is as it
/// was.
#[test]
fn a_device_that_another_track_uses_is_refused_naming_that_track() {
    let mut reader = start(&fresh_folder());
    open_midi_page(&mut reader, TEST_TRACK);
    make_device(&mut reader, BASS_SYNTH);
    open_midi_page(&mut reader, MATRIX_TRACK);
    choose_in(&mut reader, MSG_DEVICE_LABEL, BASS_SYNTH);
    assert_eq!(status(&reader), format!("Device already in use: track ({TEST_TRACK})"));
    assert_eq!(shown_device(&reader).as_deref(), Some(NONE));
}

/// A device renamed is renamed in the open set, also in what an undo brings back, and a rename to a name in use is
/// refused with the dialog still open.
#[test]
fn a_device_renamed_is_renamed_in_the_open_set() {
    let mut reader = start(&fresh_folder());
    open_midi_page(&mut reader, TEST_TRACK);
    make_device(&mut reader, BASS_SYNTH);
    open_midi_page(&mut reader, MATRIX_TRACK);
    make_device(&mut reader, LEAD_SYNTH);
    click_beside_device(&mut reader, Command::EditDevice);
    type_in_dialog(&mut reader, MSG_NAME_LABEL, BASS_SYNTH);
    reader.send(choose(Command::Yes));
    assert_eq!(status(&reader), format!("the name ({BASS_SYNTH}) is already in use"));
    assert_eq!(reader.subwindow_title(), Some(MSG_EDIT_DEVICE_TITLE), "to be corrected");
    let renamed = "Second synth";
    type_in_dialog(&mut reader, MSG_NAME_LABEL, renamed);
    reader.send(choose(Command::Yes));
    assert_eq!(shown_device(&reader).as_deref(), Some(renamed));
    choose_in(&mut reader, MSG_DEVICE_LABEL, NONE);
    reader.press(UNDO_KEY);
    assert_eq!(shown_device(&reader).as_deref(), Some(renamed), "undone to the new name");
    assert_eq!(listed_devices(&mut reader), [NONE, BASS_SYNTH, renamed]);
}

/// Another of the set's songs chosen in the songs' dropdown, by its name.
fn choose_song(reader: &mut UiDescriptionReader, name: &str) {
    reader.send(choose(Command::Songs));
    assert!(reader.click_subwindow_row(name), "the dropdown lists {name}");
}

/// Delete takes a device out of the list and leaves every track that uses it, in each of the set's songs, with none, a
/// track on another device as it was. Undo gives the tracks their device's name back, not set up until New makes it
/// again.
#[test]
fn delete_takes_a_device_out_of_the_list_and_off_every_track() {
    let folder = fresh_folder();
    let mut document = Document::open(Path::new(TEST_SET)).expect("the tests' set opens");
    let first_song = document.current_song_name().to_string();
    copy_song(&mut document);
    let mut reader = start_window(window_on(document), &folder);
    open_midi_page(&mut reader, TEST_TRACK);
    make_device(&mut reader, BASS_SYNTH);
    open_midi_page(&mut reader, MATRIX_TRACK);
    make_device(&mut reader, LEAD_SYNTH);
    choose_song(&mut reader, NEW_SONG);
    open_midi_page(&mut reader, TEST_TRACK);
    choose_in(&mut reader, MSG_DEVICE_LABEL, BASS_SYNTH);
    assert_eq!(shown_device(&reader).as_deref(), Some(BASS_SYNTH));

    click_beside_device(&mut reader, Command::EditDevice);
    reader.send(choose(Command::DeleteEdited));
    assert!(!reader.is_subwindow_open(), "{}", status(&reader));
    assert_eq!(shown_device(&reader).as_deref(), Some(NONE));
    assert_eq!(listed_devices(&mut reader), [NONE, LEAD_SYNTH]);
    choose_song(&mut reader, &first_song);
    open_midi_page(&mut reader, TEST_TRACK);
    assert_eq!(shown_device(&reader).as_deref(), Some(NONE), "the other song's track too");
    open_midi_page(&mut reader, MATRIX_TRACK);
    assert_eq!(shown_device(&reader).as_deref(), Some(LEAD_SYNTH));

    reader.press(UNDO_KEY);
    open_midi_page(&mut reader, TEST_TRACK);
    assert_eq!(shown_device(&reader).as_deref(), Some(NOT_SET_UP));
    click_beside_device(&mut reader, Command::NewDevice);
    assert_eq!(dialog_value(&reader, MSG_NAME_LABEL), BASS_SYNTH);
    choose_in_dialog(&mut reader, MSG_MIDI_DEVICE_LABEL, PORT);
    reader.send(choose(Command::Yes));
    assert_eq!(shown_device(&reader).as_deref(), Some(BASS_SYNTH));
}

/// On a computer where a set's device is not set up, Device says so, and the song still plays its other tracks.
#[test]
fn a_device_that_is_not_set_up_is_shown_so_and_the_other_tracks_play() {
    let mut reader = start(&fresh_folder());
    open_midi_page(&mut reader, TEST_TRACK);
    make_device(&mut reader, BASS_SYNTH);
    let mut reader = start_window(reader.into_window(), &fresh_folder());
    assert_eq!(shown_device(&reader).as_deref(), Some(NOT_SET_UP));
    reader.send(choose(Command::Play));
    assert!(reader.window().is_playing(), "{:?}", reader.status());
}

/// A file of devices that cannot be read stays as it is: the program starts, says so, and changes no device.
#[test]
fn a_file_of_devices_that_cannot_be_read_is_not_written_over() {
    let folder = fresh_folder();
    let file = folder.join(DEVICES_FILE);
    let unreadable = "devices: a line edited by hand\n";
    std::fs::write(&file, unreadable).expect("the file is written");
    let mut reader = start(&folder);
    assert!(status(&reader).contains(DEVICES_FILE), "{}", status(&reader));
    open_midi_page(&mut reader, TEST_TRACK);
    click_beside_device(&mut reader, Command::NewDevice);
    assert_ne!(reader.subwindow_title(), Some(MSG_NEW_DEVICE_TITLE));
    assert_eq!(std::fs::read_to_string(&file).expect("the file"), unreadable);
}
