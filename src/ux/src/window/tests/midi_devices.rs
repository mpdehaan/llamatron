// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The computer's MIDI devices as a person sets them up in the MIDI block of a track's Instrument page: its fields, which
//! play as they are set, Device, which loads what a device saves, and New Device, Save and Delete at the block's foot;
//! what the page shows of a device with an audio input and of one that is not set up.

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
use llamatron_session::navigation::focus::Focus;
use llamatron_strings::labels::MSG_MIDI_ENGINE;
use llamatron_strings::midi_devices::{
    MSG_AUDIO_INPUT_LABEL, MSG_FIRST_INPUT_LABEL, MSG_GAIN_LABEL, MSG_INPUTS_LABEL, MSG_MEASURING,
    MSG_MIDI_CHANNEL_LABEL, MSG_MIDI_DEVICE_LABEL, MSG_MONO, MSG_NOTHING_HEARD, MSG_STEREO,
};
use llamatron_strings::synths::{MSG_DEVICE_LABEL, MSG_ENGINE_LABEL, MSG_LATENCY_LABEL};
use llamatron_strings::text::labels::MSG_NAME_LABEL;

use super::choose;
use super::effect_slots::{choose_effect, every_effect};
use super::part_tiles::choose_in;
use super::set_page::saved_path;
use super::silent_tracks::copy_song;
use crate::description::details::UiFieldControl;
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

/// The place of the page's field of a label, whichever column of the block it is in.
fn place_of(reader: &UiDescriptionReader, label: &str) -> Focus {
    let field = reader.field(label).and_then(|field| field.id().cloned());
    Focus::Field(field.unwrap_or_else(|| panic!("{label} is on the page")))
}

/// A text or a number typed in a field of the block.
pub(super) fn type_in(reader: &mut UiDescriptionReader, label: &str, value: impl Display) {
    let place = place_of(reader, label);
    assert!(reader.click_place(&place, UiClickCount::Double), "{label} is in the block");
    assert!(reader.type_in_box(&value.to_string()), "{label} is typed in a box");
    reader.press(Key::Enter);
}

/// A button at the block's foot pressed.
pub(super) fn press_button(reader: &mut UiDescriptionReader, command: Command) {
    assert!(reader.click_tab_button(command), "{command:?} is at the block's foot");
}

fn can_press(reader: &UiDescriptionReader, command: Command) -> bool {
    let button = reader.tab_button(command).expect("the button is at the block's foot");
    button.availability == Availability::Enabled
}

/// Delete pressed and its question answered with YES.
pub(super) fn delete_device(reader: &mut UiDescriptionReader) {
    press_button(reader, Command::DeleteDevice);
    reader.send(choose(Command::Yes));
    assert!(!reader.is_subwindow_open(), "{}", status(reader));
}

/// A device of a name on the first port, set up and saved on the page shown.
fn save_device(reader: &mut UiDescriptionReader, name: &str) {
    press_button(reader, Command::NewDevice);
    type_in(reader, MSG_NAME_LABEL, name);
    choose_in(reader, MSG_MIDI_DEVICE_LABEL, PORT);
    press_button(reader, Command::SaveDevice);
    assert_eq!(shown(reader, MSG_DEVICE_LABEL), name, "{}", status(reader));
}

/// The value that a field of the block shows.
fn shown(reader: &UiDescriptionReader, label: &str) -> String {
    reader.value(label).map(str::to_string).unwrap_or_else(|| panic!("{label} is in the block"))
}

/// The devices that Device lists on the page shown, the list closed again.
fn listed_devices(reader: &mut UiDescriptionReader) -> Vec<String> {
    let place = place_of(reader, MSG_DEVICE_LABEL);
    assert!(reader.click_place(&place, UiClickCount::Single));
    let listed = reader.subwindow_rows();
    reader.press(Key::Escape);
    listed
}

fn status(reader: &UiDescriptionReader) -> String {
    reader.status().map(|status| status.text.clone()).unwrap_or_default()
}

/// Every setting of the block, set by its field, with no Device chosen, then named and saved: the device is in every
/// set's Device list, there also at the program's next start with what was set, and the track plays it.
#[test]
fn settings_chosen_before_a_device_are_saved_under_the_name_typed() {
    let (channel, latency, gain) = (3, 12, -6);
    let folder = fresh_folder();
    let mut reader = start(&folder);
    open_midi_page(&mut reader, TEST_TRACK);
    choose_in(&mut reader, MSG_MIDI_DEVICE_LABEL, OTHER_PORT);
    type_in(&mut reader, MSG_MIDI_CHANNEL_LABEL, channel);
    type_in(&mut reader, MSG_LATENCY_LABEL, latency);
    choose_in(&mut reader, MSG_AUDIO_INPUT_LABEL, INTERFACE.0);
    choose_in(&mut reader, MSG_INPUTS_LABEL, MSG_STEREO);
    choose_in(&mut reader, MSG_FIRST_INPUT_LABEL, "3 & 4");
    type_in(&mut reader, MSG_GAIN_LABEL, gain);
    assert_eq!(shown(&reader, MSG_DEVICE_LABEL), NONE);
    assert!(!can_press(&reader, Command::SaveDevice), "it has no name");
    type_in(&mut reader, MSG_NAME_LABEL, BASS_SYNTH);
    assert_eq!(listed_devices(&mut reader), [NONE], "nothing is saved yet");
    press_button(&mut reader, Command::SaveDevice);
    assert_eq!(shown(&reader, MSG_DEVICE_LABEL), BASS_SYNTH, "{}", status(&reader));
    assert!(!can_press(&reader, Command::SaveDevice), "nothing is changed");

    let mut next = start(&folder);
    open_midi_page(&mut next, KIT_TRACK);
    assert_eq!(listed_devices(&mut next), [NONE, BASS_SYNTH]);
    choose_in(&mut next, MSG_DEVICE_LABEL, BASS_SYNTH);
    let expected = [
        (MSG_NAME_LABEL, BASS_SYNTH.to_string()),
        (MSG_MIDI_DEVICE_LABEL, OTHER_PORT.to_string()),
        (MSG_MIDI_CHANNEL_LABEL, channel.to_string()),
        (MSG_LATENCY_LABEL, format!("{latency} ms")),
        (MSG_AUDIO_INPUT_LABEL, INTERFACE.0.to_string()),
        (MSG_INPUTS_LABEL, MSG_STEREO.to_string()),
        (MSG_FIRST_INPUT_LABEL, "3 & 4".to_string()),
        (MSG_GAIN_LABEL, format!("{gain} dB")),
    ];
    for (label, value) in expected {
        assert_eq!(shown(&next, label), value, "{label}");
    }
}

/// A field changed is a change of the track, which Device chosen again drops; Undo brings it back.
#[test]
fn choosing_the_device_again_drops_the_changes_and_undo_brings_them_back() {
    let changed = 7;
    let mut reader = start(&fresh_folder());
    open_midi_page(&mut reader, TEST_TRACK);
    save_device(&mut reader, BASS_SYNTH);
    let saved = shown_latency(&reader);
    type_in(&mut reader, MSG_LATENCY_LABEL, changed);
    assert_eq!(shown_latency(&reader), changed);
    assert!(can_press(&reader, Command::SaveDevice));
    choose_in(&mut reader, MSG_DEVICE_LABEL, BASS_SYNTH);
    assert_eq!(shown_latency(&reader), saved);
    assert!(!can_press(&reader, Command::SaveDevice));
    reader.press(UNDO_KEY);
    assert_eq!(shown_latency(&reader), changed);
}

/// New Device clears the block in one undo step: Save cannot be pressed until a name is typed, and the device that was
/// chosen stays as it was, in the list and in the file.
#[test]
fn new_device_clears_the_block_and_changes_no_saved_device() {
    let folder = fresh_folder();
    let file = folder.join(DEVICES_FILE);
    let mut reader = start(&folder);
    open_midi_page(&mut reader, TEST_TRACK);
    save_device(&mut reader, BASS_SYNTH);
    let saved = std::fs::read_to_string(&file).expect("the file of devices");
    choose_in(&mut reader, MSG_AUDIO_INPUT_LABEL, INTERFACE.0);
    let quieter = -6;
    type_in(&mut reader, MSG_GAIN_LABEL, quieter);
    press_button(&mut reader, Command::NewDevice);
    let cleared = [
        (MSG_DEVICE_LABEL, NONE),
        (MSG_NAME_LABEL, NONE),
        (MSG_MIDI_DEVICE_LABEL, NONE),
        (MSG_AUDIO_INPUT_LABEL, NONE),
    ];
    for (label, value) in cleared {
        assert_eq!(shown(&reader, label), value, "{label}");
    }
    choose_in(&mut reader, MSG_MIDI_DEVICE_LABEL, OTHER_PORT);
    assert!(!can_press(&reader, Command::SaveDevice), "it has no name");
    assert!(reader.click_place(&place_of(&reader, MSG_NAME_LABEL), UiClickCount::Double));
    assert_eq!(reader.box_text(), Some(""), "a name is typed from an empty text");
    reader.press(Key::Enter);
    assert!(!can_press(&reader, Command::SaveDevice), "an empty text is no name");
    assert_eq!(listed_devices(&mut reader), [NONE, BASS_SYNTH]);
    assert_eq!(std::fs::read_to_string(&file).expect("the file of devices"), saved);
    reader.press(UNDO_KEY);
    reader.press(UNDO_KEY);
    assert_eq!(shown(&reader, MSG_DEVICE_LABEL), BASS_SYNTH, "one step cleared the block");
    assert_eq!(shown(&reader, MSG_GAIN_LABEL), format!("{quieter} dB"));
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

/// Measure Latency clicked where it is among the block's fields.
pub(super) fn press_measure(reader: &mut UiDescriptionReader) {
    let measure = reader.field_button(Command::MeasureLatency).expect("the button is in the block");
    assert!(reader.click_field_button(&measure));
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

/// The latency the block shows, in milliseconds.
fn shown_latency(reader: &UiDescriptionReader) -> i64 {
    let shown = shown(reader, MSG_LATENCY_LABEL);
    let milliseconds = shown.strip_suffix(" ms").and_then(|number| number.parse().ok());
    milliseconds.expect("Latency shows milliseconds")
}

/// Measure Latency, clicked or reached by the keys, plays short notes on the synth and fills in Latency with how long
/// after them the synth is heard: as much longer as the synth itself takes longer.
#[test]
fn measure_latency_fills_in_how_long_after_its_notes_the_synth_is_heard() {
    let (quick, slow, rounding) = (12, 42, 1);
    let mut reader = start(&fresh_folder());
    plug_in_interface(Some(quick));
    open_midi_page(&mut reader, TEST_TRACK);
    choose_in(&mut reader, MSG_MIDI_DEVICE_LABEL, PORT);
    choose_in(&mut reader, MSG_AUDIO_INPUT_LABEL, INTERFACE.0);
    press_measure(&mut reader);
    wait_for_measurement(&mut reader);
    let measured = shown_latency(&reader);
    assert!(measured >= quick, "{measured} ms, {}", status(&reader));

    plug_in_interface(Some(slow));
    let latency = place_of(&reader, MSG_LATENCY_LABEL);
    assert!(reader.click_place(&latency, UiClickCount::Single));
    reader.press(Key::Down);
    reader.press(Key::Enter);
    wait_for_measurement(&mut reader);
    let longer = shown_latency(&reader) - measured;
    assert!((longer - (slow - quick)).abs() <= rounding, "{longer} ms longer");
    type_in(&mut reader, MSG_NAME_LABEL, BASS_SYNTH);
    press_button(&mut reader, Command::SaveDevice);
    assert_eq!(shown_latency(&reader), measured + longer, "it is saved as any other setting");
}

/// Where Measure Latency hears nothing, it says so and Latency stays as it was.
#[test]
fn measure_latency_that_hears_nothing_says_so_and_changes_nothing() {
    let mut reader = start(&fresh_folder());
    plug_in_interface(None);
    open_midi_page(&mut reader, TEST_TRACK);
    choose_in(&mut reader, MSG_MIDI_DEVICE_LABEL, PORT);
    choose_in(&mut reader, MSG_AUDIO_INPUT_LABEL, INTERFACE.0);
    let typed = 7;
    type_in(&mut reader, MSG_LATENCY_LABEL, typed);
    press_measure(&mut reader);
    wait_for_measurement(&mut reader);
    assert_eq!(status(&reader), MSG_NOTHING_HEARD);
    assert_eq!(shown_latency(&reader), typed);
}

/// With Audio input None, Measure Latency cannot be pressed.
#[test]
fn measure_latency_requires_an_audio_input() {
    let mut reader = start(&fresh_folder());
    open_midi_page(&mut reader, TEST_TRACK);
    choose_in(&mut reader, MSG_MIDI_DEVICE_LABEL, PORT);
    assert_eq!(shown(&reader, MSG_AUDIO_INPUT_LABEL), NONE);
    press_measure(&mut reader);
    assert_ne!(status(&reader), MSG_MEASURING);
}

/// The labels of the bars that show the levels of the audio inputs.
fn level_labels(reader: &UiDescriptionReader) -> Vec<String> {
    let fields = reader.tab_fields_first();
    let levels = fields.filter(|field| matches!(field.control, UiFieldControl::Level { .. }));
    levels.map(|field| field.label.clone()).collect()
}

/// A bar shows the level of each input chosen, by its number: one for Mono, two for Stereo, and none without an audio
/// input. The keys pass them by.
#[test]
fn each_input_chosen_has_a_bar_of_its_level() {
    let mut reader = start(&fresh_folder());
    open_midi_page(&mut reader, TEST_TRACK);
    assert_eq!(level_labels(&reader), Vec::<String>::new());
    choose_in(&mut reader, MSG_AUDIO_INPUT_LABEL, INTERFACE.0);
    choose_in(&mut reader, MSG_INPUTS_LABEL, MSG_STEREO);
    choose_in(&mut reader, MSG_FIRST_INPUT_LABEL, "3 & 4");
    assert_eq!(level_labels(&reader), ["Level 3", "Level 4"]);
    choose_in(&mut reader, MSG_INPUTS_LABEL, MSG_MONO);
    assert_eq!(level_labels(&reader), ["Level 3"]);
    let gain = place_of(&reader, MSG_GAIN_LABEL);
    assert!(reader.click_place(&gain, UiClickCount::Single));
    reader.press(Key::Down);
    assert_ne!(reader.cursor_name().as_deref(), Some("Level 3"));
}

/// With an audio input the track's page has the four effect slots, one of which takes an effect and shows its picture;
/// with none it has no slot.
#[test]
fn a_device_with_an_audio_input_has_effect_slots_on_its_tracks_page() {
    let mut reader = start(&fresh_folder());
    open_midi_page(&mut reader, TEST_TRACK);
    save_device(&mut reader, BASS_SYNTH);
    assert!(every_effect(&reader).is_empty(), "no effects without an audio input");
    choose_in(&mut reader, MSG_AUDIO_INPUT_LABEL, INTERFACE.0);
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
    save_device(&mut reader, BASS_SYNTH);
    open_midi_page(&mut reader, MATRIX_TRACK);
    choose_in(&mut reader, MSG_DEVICE_LABEL, BASS_SYNTH);
    assert_eq!(status(&reader), format!("Device already in use: track ({TEST_TRACK})"));
    assert_eq!(shown(&reader, MSG_DEVICE_LABEL), NONE);
}

/// The Latency and the Name typed on a page whose device is saved, and Save pressed.
fn save_changed(reader: &mut UiDescriptionReader, latency: i64, name: &str) {
    type_in(reader, MSG_LATENCY_LABEL, latency);
    type_in(reader, MSG_NAME_LABEL, name);
    press_button(reader, Command::SaveDevice);
}

/// Save with a changed Name adds a device: both are in the list and in the file, the first with its settings as they were
/// saved, and the track of another song still plays the first. Undo gives the track its device and its changes back, and
/// the new device stays in the list.
#[test]
fn saving_under_another_name_leaves_the_device_there_was() {
    let changed = 7;
    let folder = fresh_folder();
    let mut document = Document::open(Path::new(TEST_SET)).expect("the tests' set opens");
    let first_song = document.current_song_name().to_string();
    copy_song(&mut document);
    let mut reader = start_window(window_on(document), &folder);
    open_midi_page(&mut reader, TEST_TRACK);
    save_device(&mut reader, BASS_SYNTH);
    let saved = shown_latency(&reader);
    choose_song(&mut reader, NEW_SONG);
    open_midi_page(&mut reader, TEST_TRACK);
    choose_in(&mut reader, MSG_DEVICE_LABEL, BASS_SYNTH);
    choose_song(&mut reader, &first_song);
    open_midi_page(&mut reader, TEST_TRACK);

    save_changed(&mut reader, changed, LEAD_SYNTH);
    assert_eq!(shown(&reader, MSG_DEVICE_LABEL), LEAD_SYNTH, "{}", status(&reader));
    assert_eq!(shown_latency(&reader), changed);
    assert!(!can_press(&reader, Command::SaveDevice), "nothing is changed");
    reader.press(UNDO_KEY);
    assert_eq!(shown(&reader, MSG_DEVICE_LABEL), BASS_SYNTH);
    assert_eq!(shown(&reader, MSG_NAME_LABEL), LEAD_SYNTH, "the changes are back");
    assert_eq!(shown_latency(&reader), changed);
    assert_eq!(listed_devices(&mut reader), [NONE, BASS_SYNTH, LEAD_SYNTH]);
    choose_song(&mut reader, NEW_SONG);
    open_midi_page(&mut reader, TEST_TRACK);
    assert_eq!(shown(&reader, MSG_DEVICE_LABEL), BASS_SYNTH);
    assert_eq!(shown_latency(&reader), saved);

    let mut next = start(&folder);
    open_midi_page(&mut next, TEST_TRACK);
    assert_eq!(listed_devices(&mut next), [NONE, BASS_SYNTH, LEAD_SYNTH]);
    for (device, latency) in [(BASS_SYNTH, saved), (LEAD_SYNTH, changed)] {
        choose_in(&mut next, MSG_DEVICE_LABEL, device);
        assert_eq!(shown_latency(&next), latency, "{device}");
    }
}

/// The name of another device is refused, the Name typed still there to be corrected; the device's own name in other
/// capitals updates it.
#[test]
fn a_taken_name_is_refused_and_other_capitals_update_the_device() {
    let changed = 7;
    let mut reader = start(&fresh_folder());
    open_midi_page(&mut reader, TEST_TRACK);
    save_device(&mut reader, BASS_SYNTH);
    open_midi_page(&mut reader, MATRIX_TRACK);
    save_device(&mut reader, LEAD_SYNTH);
    save_changed(&mut reader, changed, BASS_SYNTH);
    assert_eq!(status(&reader), format!("the name ({BASS_SYNTH}) is already in use"));
    assert_eq!(shown(&reader, MSG_NAME_LABEL), BASS_SYNTH);
    assert_eq!(shown(&reader, MSG_DEVICE_LABEL), LEAD_SYNTH);
    assert_eq!(listed_devices(&mut reader), [NONE, BASS_SYNTH, LEAD_SYNTH]);
    let recased = "LEAD synth";
    save_changed(&mut reader, changed, recased);
    assert_eq!(shown(&reader, MSG_DEVICE_LABEL), recased, "{}", status(&reader));
    assert_eq!(listed_devices(&mut reader), [NONE, BASS_SYNTH, recased]);
}

/// Another of the set's songs chosen in the songs' dropdown, by its name.
fn choose_song(reader: &mut UiDescriptionReader, name: &str) {
    reader.send(choose(Command::Songs));
    assert!(reader.click_subwindow_row(name), "the dropdown lists {name}");
}

/// Delete asks first, by the device's saved name, and changes nothing where the answer is NO or ESC.
#[test]
fn delete_asks_and_changes_nothing_when_refused() {
    let mut reader = start(&fresh_folder());
    open_midi_page(&mut reader, TEST_TRACK);
    assert!(!can_press(&reader, Command::DeleteDevice), "no device is chosen");
    save_device(&mut reader, BASS_SYNTH);
    type_in(&mut reader, MSG_NAME_LABEL, LEAD_SYNTH);
    let answers: &[fn(&mut UiDescriptionReader)] = &[
        |reader| {
            reader.send(choose(Command::No));
        },
        |reader| {
            reader.press(Key::Escape);
        },
    ];
    for refuse in answers {
        press_button(&mut reader, Command::DeleteDevice);
        assert_eq!(reader.subwindow_title(), Some("Delete global settings for Bass synth?"));
        refuse(&mut reader);
        assert!(!reader.is_subwindow_open());
        assert_eq!(shown(&reader, MSG_DEVICE_LABEL), BASS_SYNTH);
        assert_eq!(shown(&reader, MSG_NAME_LABEL), LEAD_SYNTH);
        assert_eq!(listed_devices(&mut reader), [NONE, BASS_SYNTH]);
    }
}

/// Delete answered with YES takes a device out of the list and leaves every track that uses it, in each of the set's
/// songs, with none, a track on another device as it was. Undo gives the tracks their device's name back, not set up
/// until its settings are saved again.
#[test]
fn delete_takes_a_device_out_of_the_list_and_off_every_track() {
    let folder = fresh_folder();
    let mut document = Document::open(Path::new(TEST_SET)).expect("the tests' set opens");
    let first_song = document.current_song_name().to_string();
    copy_song(&mut document);
    let mut reader = start_window(window_on(document), &folder);
    open_midi_page(&mut reader, TEST_TRACK);
    save_device(&mut reader, BASS_SYNTH);
    open_midi_page(&mut reader, MATRIX_TRACK);
    save_device(&mut reader, LEAD_SYNTH);
    choose_song(&mut reader, NEW_SONG);
    open_midi_page(&mut reader, TEST_TRACK);
    choose_in(&mut reader, MSG_DEVICE_LABEL, BASS_SYNTH);

    delete_device(&mut reader);
    assert_eq!(shown(&reader, MSG_DEVICE_LABEL), NONE);
    assert_eq!(shown(&reader, MSG_MIDI_DEVICE_LABEL), NONE, "the device's settings are gone");
    assert_eq!(listed_devices(&mut reader), [NONE, LEAD_SYNTH]);
    choose_song(&mut reader, &first_song);
    open_midi_page(&mut reader, TEST_TRACK);
    assert_eq!(shown(&reader, MSG_DEVICE_LABEL), NONE, "the other song's track too");
    open_midi_page(&mut reader, MATRIX_TRACK);
    assert_eq!(shown(&reader, MSG_DEVICE_LABEL), LEAD_SYNTH);

    reader.press(UNDO_KEY);
    open_midi_page(&mut reader, TEST_TRACK);
    assert_eq!(shown(&reader, MSG_DEVICE_LABEL), NOT_SET_UP);
    assert_eq!(shown(&reader, MSG_NAME_LABEL), BASS_SYNTH);
    choose_in(&mut reader, MSG_MIDI_DEVICE_LABEL, PORT);
    press_button(&mut reader, Command::SaveDevice);
    assert_eq!(shown(&reader, MSG_DEVICE_LABEL), BASS_SYNTH);
}

/// On a computer where a set's device is not set up, Device says so, and the song still plays its other tracks.
#[test]
fn a_device_that_is_not_set_up_is_shown_so_and_the_other_tracks_play() {
    let mut reader = start(&fresh_folder());
    open_midi_page(&mut reader, TEST_TRACK);
    save_device(&mut reader, BASS_SYNTH);
    let mut reader = start_window(reader.into_window(), &fresh_folder());
    assert_eq!(shown(&reader, MSG_DEVICE_LABEL), NOT_SET_UP);
    reader.send(choose(Command::Play));
    assert!(reader.window().is_playing(), "{:?}", reader.status());
}

/// A file of devices that cannot be read stays as it is: the program starts, says so, and saves no device.
#[test]
fn a_file_of_devices_that_cannot_be_read_is_not_written_over() {
    let folder = fresh_folder();
    let file = folder.join(DEVICES_FILE);
    let unreadable = "devices: a line edited by hand\n";
    std::fs::write(&file, unreadable).expect("the file is written");
    let mut reader = start(&folder);
    assert!(status(&reader).contains(DEVICES_FILE), "{}", status(&reader));
    open_midi_page(&mut reader, TEST_TRACK);
    type_in(&mut reader, MSG_NAME_LABEL, BASS_SYNTH);
    press_button(&mut reader, Command::SaveDevice);
    assert!(status(&reader).contains(DEVICES_FILE), "{}", status(&reader));
    assert_eq!(shown(&reader, MSG_DEVICE_LABEL), NONE);
    assert_eq!(std::fs::read_to_string(&file).expect("the file"), unreadable);
}
