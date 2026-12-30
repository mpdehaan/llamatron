// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A track's Instrument page with Plugin chosen, as a person meets it, the test plugins found in place of the
//! computer's: a synth picked shows its name at once and the turning mark in Open and on the track until it loads, one
//! undo step, its own window then opened; an effect, or a plugin that cannot be loaded, refused on the status
//! line, nothing changed; the plugin's own window closed leaving it loaded, and a change made there saved with its
//! instrument as no undo step.

use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};

use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_document::testing::fixtures;
use llamatron_document::testing::found::track_named;
use llamatron_document::Document;
use llamatron_exporters::constants::export_kinds::ExportKind;
use llamatron_model::commands::availability::Availability;
use llamatron_model::commands::command::Command;
use llamatron_model::file::constants::file_format::{
    PatternRowWords, SetSectionWords, KEYSWITCH_SLOT_COUNT,
};
use llamatron_model::objects::instrument::named_keyswitch::NamedKeyswitch;
use llamatron_model::objects::instrument::owner::InstrumentOwner;
use llamatron_model::objects::instrument::{SavedPluginState, COMPONENT_STATE};
use llamatron_model::objects::plugin_places::PluginPlace;
use llamatron_playback::plugins::{find_plugins_in, offer_installed_plugins};
use llamatron_playback::realtime::keys::KeyEngine;
use llamatron_session::input::key::Key;
use llamatron_session::navigation::focus::Focus;
use llamatron_session::navigation::KeyRegion;
use llamatron_strings::labels::{MSG_PLUGIN_ENGINE, MSG_PLUGIN_LABEL};
use llamatron_strings::marks::MSG_NONE_SHOWN;
use llamatron_strings::messages::{MSG_PLUGIN_IS_AN_EFFECT, MSG_PLUGIN_NOT_LOADED};
use llamatron_strings::{fill, named};
use llamatron_test_plugins::{
    make_bundle, received_notes, synth_state, test_folder, ModuleInfo, TestPluginKind,
    STARTING_DELAY, STARTING_LEVEL, WINDOW_LEVEL,
};

use super::plugin_effects::open_availability;
use crate::lights::UiLightState;
use crate::testing::constants::{ENGINE_FIELD, KEYSWITCH_NAME, TEST_TRACK};
use crate::testing::{window_on, UiDescriptionReader};
use crate::window::input::UiClickCount;
use crate::window::keyboard_keys_tests::{pressed, released};
use crate::window::tests::exporting::{empty_folder, export_into};
use crate::window::tests::{choose, ARRANGE_KEY};
use crate::window::UiWindow;

/// The key of Undo.
const UNDO_KEY: Key = Key::Control('z');
/// How long a test plugin may take to load, and how often the window is ticked meanwhile.
const LOAD_DEADLINE: Duration = Duration::from_secs(10);
const TICK: Duration = Duration::from_millis(5);
/// How long the notes of a song of a few seconds may take to reach a plugin, on a computer busy with other work.
const RECEIVED_DEADLINE: Duration = Duration::from_secs(60);
/// How long each Listen of a plugin track is heard, several of its notes, and the longest its sound may take to end
/// at Stop.
const LISTENED: Duration = Duration::from_millis(1500);

/// The test synth and the test effect found as the computer's plugins, the effect with no moduleinfo.json, as some
/// installed effects have none, so that the picker lists it.
pub(super) fn find_test_plugins() {
    find_test_plugins_in(test_folder());
}

/// The test synth and the test effect made in a folder and found as the computer's plugins, beside any other there.
pub(super) fn find_test_plugins_in(folder: std::path::PathBuf) {
    make_bundle(&folder, TestPluginKind::Synth, ModuleInfo::Written);
    make_bundle(&folder, TestPluginKind::Effect, ModuleInfo::Absent);
    find_plugins_in(vec![folder]);
    offer_installed_plugins();
}

/// The Instrument page of the tests' track with Plugin chosen in its Engine field, the test plugins found.
fn on_plugin_engine() -> UiDescriptionReader {
    find_test_plugins();
    on_plugin_engine_of_plugins_found()
}

/// The Instrument page of the tests' track with Plugin chosen in its Engine field, among the plugins found already.
pub(super) fn on_plugin_engine_of_plugins_found() -> UiDescriptionReader {
    on_plugin_engine_of(UiDescriptionReader::new(), TEST_TRACK)
}

/// The Instrument page of a window's track with Plugin chosen in its Engine field, among the plugins found already.
fn on_plugin_engine_of(mut reader: UiDescriptionReader, track: &str) -> UiDescriptionReader {
    assert!(reader.open_instrument(track), "the track's Instrument page opens");
    assert!(reader.click(ENGINE_FIELD, UiClickCount::Single), "the Engine's picker opens");
    assert!(reader.click_subwindow_row(MSG_PLUGIN_ENGINE), "Plugin is offered");
    reader
}

/// A plugin picked by its name in the Plugin field's picker.
pub(super) fn pick(reader: &mut UiDescriptionReader, name: &str) {
    open_plugin_picker(reader);
    pick_offered(reader, name);
}

/// The Plugin field's picker opened by a click on the field.
pub(super) fn open_plugin_picker(reader: &mut UiDescriptionReader) {
    let id = reader.field(MSG_PLUGIN_LABEL).and_then(|field| field.id().cloned());
    let field = Focus::Field(id.expect("the page shows the Plugin field"));
    assert!(reader.click_place(&field, UiClickCount::Single), "the Plugin's picker opens");
}

/// A plugin picked by its name in the picker open.
fn pick_offered(reader: &mut UiDescriptionReader, name: &str) {
    let offered = reader.subwindow_rows();
    assert!(reader.click_subwindow_row(name), "{name} is offered: {offered:?}");
}

/// The block of its sound engine's state that the tests' track's instrument saves; none where it saves none.
fn component_state(reader: &UiDescriptionReader) -> Option<Vec<u8>> {
    let document = &reader.window().session.document;
    let track = track_named(document.song(), TEST_TRACK)?;
    let key = InstrumentOwner { song: document.current_song_name(), track }.key();
    document.setlist().instrument(&key)?.own(&COMPONENT_STATE).map(|block| block.to_vec())
}

/// The window ticked, as between inputs, until the tests' track's instrument saves a state.
fn wait_for_state(reader: &mut UiDescriptionReader, state: &[u8]) {
    let began = Instant::now();
    while component_state(reader).as_deref() != Some(state) {
        assert!(began.elapsed() < LOAD_DEADLINE, "the plugin's state was not saved");
        std::thread::sleep(TICK);
        reader.tick();
        reader.read();
    }
}

/// Whether Open shows the turning mark, on a track's Plugin tab or in an FX slot.
pub(super) fn is_open_loading(reader: &UiDescriptionReader) -> bool {
    let open = open_button(reader).or_else(|| open_availability(reader));
    open == Some(Availability::Loading)
}

/// Whether a light of Arrange's shows the turning mark.
pub(super) fn is_a_light_loading(reader: &mut UiDescriptionReader) -> bool {
    reader.frame().lights.iter().any(|light| light.state == UiLightState::Loading)
}

/// The window ticked, as between inputs, until Open no longer shows the turning mark.
pub(super) fn wait_for_load(reader: &mut UiDescriptionReader) {
    let began = Instant::now();
    while is_open_loading(reader) {
        assert!(began.elapsed() < LOAD_DEADLINE, "the plugin was not answered");
        std::thread::sleep(TICK);
        reader.tick();
        reader.read();
    }
}

/// Open's button at the foot of the plugin's settings, as it is now.
pub(super) fn open_button(reader: &UiDescriptionReader) -> Option<Availability> {
    reader.tab_button(Command::OpenPlugin).map(|button| button.availability)
}

/// Open clicked, at the foot of the plugin's settings.
fn click_open(reader: &mut UiDescriptionReader) {
    assert!(
        reader.click_tab_button(Command::OpenPlugin),
        "Open is at the foot of the plugin's settings"
    );
}

/// Choosing Plugin shows the Plugin field with "(none)" and Open that cannot be pressed yet (acceptance test 1).
#[test]
fn plugin_chosen_shows_the_plugin_field_with_none_and_open_dim() {
    let reader = on_plugin_engine();
    assert_eq!(reader.value(MSG_PLUGIN_LABEL), Some(MSG_NONE_SHOWN));
    assert_eq!(open_button(&reader), Some(Availability::Disabled), "{:?}", reader.page_buttons());
}

/// A synth picked shows its name at once, with the turning mark in Open and on the track while it loads, the set
/// unchanged until it has loaded, then Open that can be pressed, as one undo step that Undo takes back (acceptance
/// tests 5 and 9).
#[test]
fn a_synth_picked_shows_its_name_and_turns_a_mark_in_open_until_loaded_as_one_undo_step() {
    let mut reader = on_plugin_engine();
    let steps = reader.window().session.document.undo_step_count();
    let name = TestPluginKind::Synth.name();
    pick(&mut reader, name);
    assert!(is_open_loading(&reader), "Open shows the turning mark");
    assert!(is_a_light_loading(&mut reader), "the track's light shows the turning mark");
    assert_eq!(reader.value(MSG_PLUGIN_LABEL), Some(name), "the field shows the name");
    let tab = reader.details().and_then(|page| page.chosen_tab().cloned());
    let detail = tab.and_then(|tab| tab.tile).map(|tile| tile.detail);
    assert_eq!(detail.as_deref(), Some(name), "the head of the Plugin tile shows the name");
    let undo_steps = reader.window().session.document.undo_step_count();
    assert_eq!(undo_steps, steps, "the set waits for the load");
    wait_for_load(&mut reader);
    assert_eq!(reader.value(MSG_PLUGIN_LABEL), Some(name));
    assert!(!is_a_light_loading(&mut reader), "the track's light stops turning");
    assert_eq!(open_button(&reader), Some(Availability::Enabled));
    assert_eq!(reader.window().session.document.undo_step_count(), steps + 1, "one undo step");
    reader.press(UNDO_KEY);
    assert_eq!(reader.value(MSG_PLUGIN_LABEL), Some(MSG_NONE_SHOWN), "Undo takes the pick back");
    reader.tick();
    reader.read();
    assert_eq!(open_button(&reader), Some(Availability::Disabled), "the plugin's process ended");
    reader.send(choose(Command::Redo));
    assert_eq!(reader.value(MSG_PLUGIN_LABEL), Some(name), "Redo gives it back");
    reader.tick();
    reader.read();
    assert!(is_open_loading(&reader), "loading again from its state");
    wait_for_load(&mut reader);
    assert_eq!(open_button(&reader), Some(Availability::Enabled));
}

/// An effect picked is refused on the status line once it has loaded, the track's instrument and the undo history as
/// they were (acceptance test 6).
#[test]
fn an_effect_picked_is_refused_on_the_status_line_and_changes_nothing() {
    let mut reader = on_plugin_engine();
    let steps = reader.window().session.document.undo_step_count();
    let name = TestPluginKind::Effect.name();
    pick(&mut reader, name);
    wait_for_load(&mut reader);
    let refused = named(MSG_PLUGIN_IS_AN_EFFECT, &[(fill::NAME, name.into())]);
    assert_eq!(reader.window().session.status().text, refused);
    assert_eq!(reader.value(MSG_PLUGIN_LABEL), Some(MSG_NONE_SHOWN));
    assert_eq!(reader.window().session.document.undo_step_count(), steps, "no undo step");
}

/// Open on a synth that has loaded sends its process the request for its window; the window closed, here at once
/// since the test synth has none, the plugin stays loaded and Open can open it again (the user's acceptance).
#[test]
fn open_asks_for_the_plugins_window_and_closing_it_leaves_the_plugin_loaded() {
    let mut reader = on_plugin_engine();
    pick(&mut reader, TestPluginKind::Synth.name());
    wait_for_load(&mut reader);
    let (first_time, second_time) = (1, 2);
    for _ in first_time..=second_time {
        click_open(&mut reader);
        reader.tick();
        reader.read();
        assert_eq!(open_button(&reader), Some(Availability::Enabled), "the plugin is loaded");
        assert!(reader.window().session.status().text.is_empty(), "nothing is refused");
    }
}

/// The PLUGIN tile at the top shows the Plugin field and Open under it, nothing is under the tiles while it is chosen,
/// and Open is not among the buttons under the page (4059 A).
#[test]
fn the_plugin_tile_shows_the_plugin_field_and_open_and_nothing_is_under_the_tiles() {
    let reader = on_plugin_engine();
    let page = reader.details().expect("the Instrument page shows");
    let tile =
        page.chosen_tab().and_then(|tab| tab.tile.clone()).expect("the PLUGIN tile is chosen");
    assert_eq!(tile.title, MSG_PLUGIN_LABEL.to_uppercase());
    assert!(tile.has_settings, "the tile shows the plugin's settings");
    assert!(page.panel.is_none(), "nothing is under the tiles");
    assert!(reader.field(MSG_PLUGIN_LABEL).is_some(), "the Plugin field");
    assert!(open_button(&reader).is_some(), "Open under it");
    assert!(!reader.page_buttons().contains(&Command::OpenPlugin), "{:?}", reader.page_buttons());
}

/// Down from the PLUGIN tile goes to the Plugin field and Down again to Open, which ENTER presses, asking for the
/// plugin's own window, as the test synth's level set as its window is asked for shows; Up goes back.
#[test]
fn down_from_the_plugin_tile_reaches_the_field_and_open_which_enter_presses() {
    let mut reader = on_plugin_engine();
    pick(&mut reader, TestPluginKind::Synth.name());
    wait_for_load(&mut reader);
    let tile = reader.tab_place(MSG_PLUGIN_LABEL);
    assert!(reader.click_place(&tile, UiClickCount::Single), "the PLUGIN tile is chosen");
    reader.press(Key::Down);
    assert_eq!(reader.cursor(), Some(reader.field_place(None, MSG_PLUGIN_LABEL)));
    reader.press(Key::Down);
    assert_eq!(reader.cursor(), Some(Focus::Button(Command::OpenPlugin)));
    reader.press(Key::Enter);
    wait_for_state(&mut reader, &synth_state(STARTING_DELAY, WINDOW_LEVEL));
    reader.press(Key::Up);
    assert_eq!(reader.cursor(), Some(reader.field_place(None, MSG_PLUGIN_LABEL)));
}

/// The test synth picked on the tests' track, its own window asked for, which set its level; and then the level it
/// starts at saved in the set and in every step of its undo history, so that a window asked for again shows.
fn picked_with_starting_level() -> UiDescriptionReader {
    let mut reader = on_plugin_engine_of_plugins_found();
    pick(&mut reader, TestPluginKind::Synth.name());
    wait_for_state(&mut reader, &synth_state(STARTING_DELAY, WINDOW_LEVEL));
    let state = SavedPluginState {
        plugin: TestPluginKind::Synth.name().to_string(),
        component: Arc::from(synth_state(STARTING_DELAY, STARTING_LEVEL)),
        controller: Arc::from([]),
    };
    reader.change_window(|window| {
        let document = &mut window.session.document;
        let track = track_named(document.song(), TEST_TRACK).expect("the tests' track");
        let place = PluginPlace::Synth { song: document.song().id(), track };
        document.change_in_every_step(|setlist| place.save_plugin_state(setlist, &state));
    });
    reader
}

/// Check that the test synth, once it has loaded and played some notes of the song, was not asked for its window: its
/// level is the one it starts at.
fn check_plays_with_no_window(reader: &mut UiDescriptionReader, folder: &Path, what: &str) {
    let received = received_notes(folder).len();
    reader.send(choose(Command::Play));
    let notes_after_loading = 8;
    wait_for_pitches(reader, folder, (received, notes_after_loading));
    let own_level = synth_state(STARTING_DELAY, STARTING_LEVEL);
    assert_eq!(component_state(reader), Some(own_level), "{what}: no window was asked for");
    reader.send(choose(Command::Stop));
}

/// A synth picked opens its own window once it has loaded, with no press of Open, as the test synth's level set as its
/// window is asked for shows; loaded with its set, it opens none, its level as it was saved (4978 A).
#[test]
fn a_synth_picked_opens_its_window_once_loaded_and_one_loaded_with_its_set_does_not() {
    let folder = test_folder();
    find_test_plugins_in(folder.clone());
    let document = picked_with_starting_level().into_window().session.document;
    let opened = Document::new(document.setlist().clone(), None);
    let mut reader = UiDescriptionReader::of(window_on(opened));
    check_plays_with_no_window(&mut reader, &folder, "loaded with its set");
}

/// A synth that Redo of its pick, or Undo of (none) picked in its place, loads again opens no window (4978 A).
#[test]
fn a_synth_that_undo_or_redo_loads_again_opens_no_window() {
    let folder = test_folder();
    find_test_plugins_in(folder.clone());
    let mut reader = picked_with_starting_level();
    reader.press(UNDO_KEY);
    assert_eq!(reader.value(MSG_PLUGIN_LABEL), Some(MSG_NONE_SHOWN), "the pick is taken back");
    reader.tick();
    reader.send(choose(Command::Redo));
    check_plays_with_no_window(&mut reader, &folder, "Redo");
    pick(&mut reader, MSG_NONE_SHOWN);
    assert_eq!(reader.value(MSG_PLUGIN_LABEL), Some(MSG_NONE_SHOWN), "the plugin is taken off");
    reader.tick();
    reader.press(UNDO_KEY);
    check_plays_with_no_window(&mut reader, &folder, "Undo");
}

/// A change in the plugin's own window, here the test synth's level, set as its window is asked for, is saved with its
/// instrument as no undo step; Undo of the pick and Redo give the plugin back as it was last left (acceptance tests 7
/// and 9, 3957 A).
#[test]
fn a_change_in_the_plugins_window_is_saved_with_its_instrument_as_no_undo_step() {
    let mut reader = on_plugin_engine();
    pick(&mut reader, TestPluginKind::Synth.name());
    wait_for_load(&mut reader);
    let steps = reader.window().session.document.undo_step_count();
    click_open(&mut reader);
    let edited = synth_state(STARTING_DELAY, WINDOW_LEVEL);
    wait_for_state(&mut reader, &edited);
    assert_eq!(reader.window().session.document.undo_step_count(), steps, "no undo step");
    reader.press(UNDO_KEY);
    reader.send(choose(Command::Redo));
    assert_eq!(component_state(&reader), Some(edited), "Redo gives back the state last left");
}

/// The loudest bands of the Output picture's spectrum while the window is ticked as between inputs for a time, each
/// once, in the order first heard; a band is counted only while the output sounds.
pub(super) fn loudest_bands_for(reader: &mut UiDescriptionReader, time: Duration) -> Vec<usize> {
    let began = Instant::now();
    let mut bands = Vec::new();
    while began.elapsed() < time {
        std::thread::sleep(TICK);
        reader.tick();
        let Some(output) = reader.frame().output.filter(|output| output.is_sounding) else {
            continue;
        };
        // A band's place is counted down from the picture's top, so the loudest has the least.
        let loudest = output.levels.iter().enumerate().min_by_key(|(_, place)| **place);
        if let Some((band, _)) = loudest {
            if !bands.contains(&band) {
                bands.push(band);
            }
        }
    }
    bands
}

/// Listen on a plugin track plays its pattern's notes through the plugin every time, a change made in the plugin's
/// window between one Listen and the next: the Output picture's loudest band moves as the notes change, never staying
/// on one note (the user's report of a Listen that became one note that did not stop).
#[test]
fn listen_on_a_plugin_track_plays_its_notes_every_time_its_window_changes_it() {
    let mut reader = on_plugin_engine();
    pick(&mut reader, TestPluginKind::Synth.name());
    wait_for_load(&mut reader);
    let listens = 3;
    for listen in 0..listens {
        click_open(&mut reader);
        wait_for_state(&mut reader, &synth_state(STARTING_DELAY, WINDOW_LEVEL));
        reader.click_button(KeyRegion::PageButtons, Command::Listen);
        let bands = loudest_bands_for(&mut reader, LISTENED);
        assert!(bands.len() > 1, "Listen {listen} plays its notes, not one: {bands:?}");
        reader.click_button(KeyRegion::PageButtons, Command::Stop);
        assert!(falls_silent_within(&mut reader, LISTENED), "Listen {listen} ends at Stop");
    }
}

/// A synth built for Intel alone is picked, opened and played as any other: its name shows once it has loaded, a change
/// made as Open asks for its window is saved in the set, and Play sends it the song's notes.
#[cfg(target_arch = "aarch64")]
#[test]
fn a_synth_built_for_intel_loads_opens_and_plays_as_any_other() {
    let folder = test_folder();
    llamatron_test_plugins::make_intel_bundle(&folder, TestPluginKind::Synth, ModuleInfo::Written);
    find_plugins_in(vec![folder.clone()]);
    offer_installed_plugins();
    let mut reader = on_plugin_engine_of_plugins_found();
    let name = TestPluginKind::Synth.name();
    pick(&mut reader, name);
    wait_for_load(&mut reader);
    assert_eq!(reader.value(MSG_PLUGIN_LABEL), Some(name));
    click_open(&mut reader);
    wait_for_state(&mut reader, &synth_state(STARTING_DELAY, WINDOW_LEVEL));
    reader.send(choose(Command::Play));
    let several = 3;
    wait_for_pitches(&mut reader, &folder, (0, several));
}

/// The key a MIDI keyboard plays on a plugin track, middle C, and how long it is down.
const KEY: u8 = 60;
const KEY_DOWN: Duration = Duration::from_millis(500);

/// Whether a MIDI key on the plugin track's Instrument page goes into the song's engine, which plays the track's one
/// plugin, and is heard on the Output picture while it is down.
fn is_key_heard_through_plugin(reader: &mut UiDescriptionReader) -> bool {
    reader.take_midi_key(pressed(KEY));
    let is_in_song = reader.window().session.playback.keys().engines() == [KeyEngine::Song];
    let is_heard = !loudest_bands_for(reader, KEY_DOWN).is_empty();
    reader.take_midi_key(released(KEY));
    is_in_song && is_heard
}

/// The key on Arrange that turns a track's Mute on and off.
const MUTE_KEY: Key = Key::Character('m');

/// The tests' track's Mute turned on or off by its key on Arrange, back on its Instrument page after.
pub(super) fn flip_mute(reader: &mut UiDescriptionReader) {
    reader.press(ARRANGE_KEY);
    let header = reader.track_header(TEST_TRACK).expect("Arrange shows the tests' track");
    assert!(reader.click_place(&header, UiClickCount::Single), "the track's header is chosen");
    reader.press(MUTE_KEY);
    assert!(reader.open_instrument(TEST_TRACK), "the track's Instrument page opens again");
}

/// A MIDI key on a plugin track whose Mute is on makes no sound, its plugin loaded, and sounds through the plugin once
/// Mute is off again (4057).
#[test]
fn a_midi_key_on_a_muted_plugin_track_makes_no_sound() {
    let mut reader = on_plugin_engine();
    pick(&mut reader, TestPluginKind::Synth.name());
    wait_for_load(&mut reader);
    flip_mute(&mut reader);
    reader.take_midi_key(pressed(KEY));
    let is_silent = reader.window().session.playback.keys().sounding().is_empty();
    reader.take_midi_key(released(KEY));
    assert!(is_silent, "a key on the muted track sounds nothing");
    flip_mute(&mut reader);
    assert!(is_key_heard_through_plugin(&mut reader), "heard through the plugin once unmuted");
}

/// A MIDI key on a plugin track sounds through the track's one plugin in the song's engine, while the song does not
/// play, while Listen plays the track, whose notes go into the song's engine too, and while the song plays (3962 A,
/// 4056 A).
#[test]
fn a_midi_key_on_a_plugin_track_is_heard_through_its_one_plugin() {
    let mut reader = on_plugin_engine();
    pick(&mut reader, TestPluginKind::Synth.name());
    wait_for_load(&mut reader);
    assert!(is_key_heard_through_plugin(&mut reader), "while the song does not play");
    reader.click_button(KeyRegion::PageButtons, Command::Listen);
    assert!(is_key_heard_through_plugin(&mut reader), "while Listen plays the plugin");
    reader.click_button(KeyRegion::PageButtons, Command::Stop);
    reader.send(choose(Command::Play));
    assert!(is_key_heard_through_plugin(&mut reader), "while the song plays");
}

/// The note of the first slot of the new set's track's Keyswitch Map, C0.
const KEYSWITCH_NOTE: i64 = 24;

/// A window on a new set, whose song is one short clip, with the first slot named in its first track's Keyswitch Map and
/// asked for on every step of the clip's pattern.
fn keyswitched_window() -> UiWindow {
    let mut document = fixtures::empty_set();
    let track = document.song().track_ids()[0];
    let key = InstrumentOwner { song: document.current_song_name(), track }.key();
    let mut slots = vec![NamedKeyswitch::default(); KEYSWITCH_SLOT_COUNT as usize];
    slots[0] = NamedKeyswitch::new(KEYSWITCH_NAME, KEYSWITCH_NOTE).expect("a keyswitch");
    let first_slot = Data::List(vec![Data::whole(0)]);
    document.change_set(|set| {
        set.change_instrument(&key, |held| held.set_keyswitch_map(slots)).expect("the map");
        let name = set.names_of(SetSectionWords::PATTERNS).swap_remove(0);
        let pattern = set.pattern_mut(&name).expect("the clip's pattern");
        for step in 0..pattern.step_count() as usize {
            let asked =
                pattern.set_value(PatternRowWords::KEYSWITCH, step, Some(first_slot.clone()));
            asked.expect("the step asks for the slot");
        }
    });
    window_on(document)
}

/// The pitches of the notes the test synth has received after the first of them, in the order it received them.
fn pitches_after(folder: &Path, first: usize) -> Vec<i64> {
    received_notes(folder).iter().skip(first).map(|note| i64::from(note.pitch)).collect()
}

/// The pitches the test synth receives after the first of them, the window ticked as between inputs until it has
/// received this many more.
pub(super) fn wait_for_pitches(
    reader: &mut UiDescriptionReader,
    folder: &Path,
    (first, count): (usize, usize),
) -> Vec<i64> {
    let began = Instant::now();
    loop {
        let received = pitches_after(folder, first);
        if received.len() >= count {
            return received;
        }
        let waited = began.elapsed();
        assert!(waited < RECEIVED_DEADLINE, "{count} notes were not received: {received:?}");
        std::thread::sleep(TICK);
        reader.tick();
    }
}

/// A plugin track's keyswitch note reaches its plugin before the notes it changes: in the WAV export, which plays the
/// plugin offline and has sent it every note when it ends, as the song plays to its end, which sends the same notes, and
/// as Listen plays the track's clip (4373 A).
#[test]
fn a_plugin_track_sends_its_plugin_its_keyswitch_before_its_notes() {
    let folder = test_folder();
    find_test_plugins_in(folder.clone());
    let reader = UiDescriptionReader::of(keyswitched_window());
    let (track, scene) = (reader.track_names().swap_remove(0), reader.scene_names().swap_remove(0));
    let mut reader = on_plugin_engine_of(reader, &track);
    pick(&mut reader, TestPluginKind::Synth.name());
    wait_for_load(&mut reader);
    // The window gives a loaded plugin to the song's engine as it ticks, long before a person can press Play.
    reader.tick();
    export_into(&mut reader, ExportKind::Wav, &empty_folder(KEYSWITCH_FOLDER, ExportKind::Wav));
    let exported = pitches_after(&folder, 0);
    assert_eq!(exported.first(), Some(&KEYSWITCH_NOTE), "the WAV export: {exported:?}");
    assert!(exported.iter().any(|pitch| *pitch != KEYSWITCH_NOTE), "and its notes: {exported:?}");
    let song = exported.len();
    reader.play_song();
    let played = wait_for_pitches(&mut reader, &folder, (song, song));
    assert_eq!(played, exported, "the song plays the same notes in the same order");
    reader.click_button(KeyRegion::TopBar, Command::Stop);
    assert!(reader.click_cell(&track, &scene, UiClickCount::Double), "the clip opens");
    let heard = pitches_after(&folder, 0).len();
    reader.click_button(KeyRegion::TopBar, Command::Play);
    let looped = wait_for_pitches(&mut reader, &folder, (heard, song));
    assert_eq!(looped[..song], exported, "the clip looped plays them so too");
}

/// The folder under the exports' that the WAV export of a plugin track's keyswitch goes to.
const KEYSWITCH_FOLDER: &str = "plugin keyswitch";

/// Whether the Output picture shows no sound within a time, the window ticked as between inputs.
fn falls_silent_within(reader: &mut UiDescriptionReader, time: Duration) -> bool {
    let began = Instant::now();
    while began.elapsed() < time {
        std::thread::sleep(TICK);
        reader.tick();
        if !reader.frame().output.is_some_and(|output| output.is_sounding) {
            return true;
        }
    }
    false
}

/// The name of a plugin whose folder has no plugin in it, as a damaged one would, and its folder.
const DAMAGED: &str = "Damaged Synth";
const DAMAGED_FOLDER: &str = "Damaged Synth.vst3";

/// A plugin that cannot be loaded, here a folder holding no plugin, is refused on the status line as not loaded, the
/// field showing "(none)" and the undo history as it was (3990 A).
#[test]
fn a_plugin_that_cannot_be_loaded_is_refused_on_the_status_line() {
    let folder = test_folder();
    std::fs::create_dir_all(folder.join(DAMAGED_FOLDER))
        .expect("the damaged plugin's folder is made");
    find_test_plugins_in(folder);
    let mut reader = on_plugin_engine_of_plugins_found();
    let steps = reader.window().session.document.undo_step_count();
    pick(&mut reader, DAMAGED);
    wait_for_load(&mut reader);
    let refused = named(MSG_PLUGIN_NOT_LOADED, &[(fill::NAME, DAMAGED.into())]);
    assert_eq!(reader.window().session.status().text, refused);
    assert_eq!(reader.value(MSG_PLUGIN_LABEL), Some(MSG_NONE_SHOWN));
    assert_eq!(reader.window().session.document.undo_step_count(), steps, "no undo step");
}
