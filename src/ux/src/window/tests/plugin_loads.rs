// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! When a plugin is loaded and when it is unloaded, as a person's edits change what the song plays: loaded once as it
//! is picked and playing on as its song is renamed or its FX slot changes, unloaded once no track or slot of the song
//! has it, and waited for by Play.

use std::path::Path;
use std::time::{Duration, Instant};

use llamatron_core::editing::described::HasSettings as _;
use llamatron_document::Document;
use llamatron_model::commands::availability::Availability;
use llamatron_model::commands::command::Command;
use llamatron_model::objects::choices::sound_engine::SoundEngine;
use llamatron_model::objects::instrument::{Instrument, SOUND_ENGINE};
use llamatron_playback::plugins::{find_plugins_in, offer_installed_plugins};
use llamatron_session::input::key::Key;
use llamatron_session::navigation::KeyRegion;
use llamatron_strings::labels::{MSG_ACTIVE_SONG_LABEL, MSG_NAME_LABEL, MSG_PLUGIN_LABEL};
use llamatron_strings::marks::MSG_NONE_SHOWN;
use llamatron_test_plugins::{
    load_count, make_bundle, pause_loading, received_notes, resume_loading, test_folder,
    ModuleInfo, TestPluginKind,
};

use super::effect_slots::{drag_slot, slot};
use super::plugin_effects::{
    on_plugin_effect_in, on_submixer_plugin_effect_of_plugins_found, open_availability,
};
use super::plugin_tracks::{
    find_test_plugins_in, is_a_light_loading, is_open_loading, on_plugin_engine_of_plugins_found,
    open_button, pick, wait_for_load, wait_for_pitches,
};
use super::typed_texts::{answer_box, open_song_tab};
use crate::description::page::UiPageDescription;
use crate::lights::UiLightState;
use crate::testing::constants::{TEST_TRACK, UNDO_KEY};
use crate::testing::{window_on, UiDescriptionReader};
use crate::window::input::UiClickCount;
use crate::window::tests::choose;

/// The song's name after the tests rename it.
const NEW_NAME: &str = "Another Name";
/// The FX slots the tests move a plugin effect between, each with no effect on the tests' track before.
const FROM_SLOT: usize = 2;
const ONTO_SLOT: usize = 3;
/// How many more notes show that a synth plays on.
const MORE_NOTES: usize = 3;
/// How long a song may take to start once its plugins load, and how often the window shows a frame meanwhile.
const START_DEADLINE: Duration = Duration::from_secs(10);
const TICK: Duration = Duration::from_millis(5);
/// The name of a second synth installed, its bundle's, and the folder it is in beside the first one's.
const OTHER_SYNTH: &str = "Other Synth";
const OTHER_SYNTH_BUNDLE: &str = "Other Synth.vst3";
const OTHER_FOLDER: &str = "other synth";

/// The frames of the screen as the page asks for them, the window ticked between, until the page asks for no more.
fn follow_frames(reader: &mut UiDescriptionReader) {
    let began = Instant::now();
    while reader.tick_frame() {
        assert!(began.elapsed() < START_DEADLINE, "the page still asks for frames");
    }
}

/// A plugin picked, on a track's instrument, on its effect and on a mixer's effect: with no key or click after the
/// pick, the page shows the plugin's name and the turning mark in Open as it loads, and Open enabled once it has
/// loaded; and one that cannot be used there refused, the field as it was, each time it is picked.
#[test]
fn the_page_shows_how_the_load_of_a_picked_plugin_ended_with_no_input_after_the_pick() {
    let folder = test_folder();
    make_bundle(&folder, TestPluginKind::Synth, ModuleInfo::Absent);
    make_bundle(&folder, TestPluginKind::Effect, ModuleInfo::Absent);
    find_plugins_in(vec![folder]);
    offer_installed_plugins();
    let (synth, effect) = (TestPluginKind::Synth.name(), TestPluginKind::Effect.name());
    let places = [
        ("a track's instrument", on_plugin_engine_of_plugins_found(), synth, effect),
        ("a track's effect", on_plugin_effect_in(FROM_SLOT), effect, synth),
        ("a mixer's effect", on_submixer_plugin_effect_of_plugins_found(), effect, synth),
    ];
    for (place, mut reader, used, refused) in places {
        for time in ["the first time", "the second time"] {
            pick(&mut reader, refused);
            follow_frames(&mut reader);
            assert!(!is_open_loading(&reader), "{place}: {refused} is refused {time}");
            assert_eq!(reader.value(MSG_PLUGIN_LABEL), Some(MSG_NONE_SHOWN), "{place}, {time}");
        }
        pick(&mut reader, used);
        assert!(is_open_loading(&reader), "{place}: {used} loads");
        assert_eq!(reader.value(MSG_PLUGIN_LABEL), Some(used), "{place}: {used} loads");
        follow_frames(&mut reader);
        assert!(!is_open_loading(&reader), "{place}: {used} has loaded");
        assert_eq!(reader.value(MSG_PLUGIN_LABEL), Some(used), "{place}");
        let open = open_button(&reader).or_else(|| open_availability(&reader));
        assert_eq!(open, Some(Availability::Enabled), "{place}");
    }
}

/// The song renamed on its page, which Arrange's gear opens.
fn rename_song(reader: &mut UiDescriptionReader) {
    reader.press(Key::Escape);
    open_song_tab(reader);
    assert!(reader.move_to(MSG_NAME_LABEL));
    reader.press(Key::Enter);
    answer_box(reader, NEW_NAME, NEW_NAME);
}

/// The edit just done, then Undo, then Redo, each followed by what must be true after it, the window ticked between.
fn check_through_undo_and_redo(
    reader: &mut UiDescriptionReader,
    check: impl Fn(&mut UiDescriptionReader, &str),
) {
    let steps = [("the edit", None), ("Undo", Some(Command::Undo)), ("Redo", Some(Command::Redo))];
    for (step, command) in steps {
        if let Some(command) = command {
            reader.send(choose(command));
        }
        reader.tick();
        reader.read();
        check(reader, step);
    }
}

/// Check that the song plays and the test synth of a folder, loaded once, receives more notes.
fn check_synth_plays_on(reader: &mut UiDescriptionReader, folder: &Path, step: &str) {
    assert!(reader.window().session.playback.is_song_playing(), "the song plays on after {step}");
    let received = received_notes(folder).len();
    wait_for_pitches(reader, folder, (received, MORE_NOTES));
    assert_eq!(load_count(folder, TestPluginKind::Synth), 1, "loaded once, {step}");
}

/// A plugin track plays on, its plugin loaded once, as the song that plays is renamed, and at Undo and Redo of that.
#[test]
fn a_plugin_synth_plays_on_as_its_song_is_renamed() {
    let folder = test_folder();
    find_test_plugins_in(folder.clone());
    let mut reader = on_plugin_engine_of_plugins_found();
    pick(&mut reader, TestPluginKind::Synth.name());
    wait_for_load(&mut reader);
    reader.tick();
    reader.send(choose(Command::Play));
    wait_for_pitches(&mut reader, &folder, (0, MORE_NOTES));
    let old_name = reader.window().session.document.current_song_name().to_string();
    rename_song(&mut reader);
    check_through_undo_and_redo(&mut reader, |reader, step| {
        let name = if step == "Undo" { old_name.as_str() } else { NEW_NAME };
        assert_eq!(reader.value(MSG_ACTIVE_SONG_LABEL), Some(name), "the song's name, {step}");
        check_synth_plays_on(reader, &folder, step);
    });
}

/// A window's set as a set that has just opened, so that its plugins are still to load.
fn opened_again(reader: UiDescriptionReader) -> Document {
    Document::new(reader.into_window().session.document.setlist().clone(), None)
}

/// The set whose tests' track plays through the test synth, among the plugins found already, as it has just opened.
fn set_with_synth() -> Document {
    let mut picked = on_plugin_engine_of_plugins_found();
    pick(&mut picked, TestPluginKind::Synth.name());
    wait_for_load(&mut picked);
    opened_again(picked)
}

/// What the light of Arrange's first scene shows in the next frame.
fn first_scene_light(reader: &mut UiDescriptionReader) -> Option<UiLightState> {
    let Some(UiPageDescription::Arrange(arrange)) = reader.page() else { return None };
    let light = arrange.scenes.first()?.header.light;
    let report = reader.frame();
    report.lights.iter().find(|reading| reading.light == light).map(|reading| reading.state)
}

/// Play pressed while a plugin loads, a synth or an effect alone: the scene that will start shows that it waits to
/// start, from the press until it plays or until Stop ends the wait (4810 A).
#[test]
fn the_scene_that_will_start_shows_that_it_waits_while_a_plugin_loads() {
    find_test_plugins_in(test_folder());
    let sets = [("a synth", set_with_synth()), ("an effect", opened_again(on_loaded_effect()))];
    for (loading, document) in sets {
        let mut reader = UiDescriptionReader::of(window_on(document));
        assert_eq!(first_scene_light(&mut reader), Some(UiLightState::Stopped), "{loading}");
        reader.send(choose(Command::Play));
        let waiting = Some(UiLightState::QueuedToStart);
        assert_eq!(first_scene_light(&mut reader), waiting, "{loading}: Play is pressed");
        reader.send(choose(Command::Stop));
        assert_eq!(first_scene_light(&mut reader), Some(UiLightState::Stopped), "{loading}: Stop");
        reader.send(choose(Command::Play));
        let began = Instant::now();
        while first_scene_light(&mut reader) == waiting && began.elapsed() < START_DEADLINE {
            std::thread::sleep(TICK);
        }
        let playing = Some(UiLightState::Playing);
        assert_eq!(first_scene_light(&mut reader), playing, "{loading}: the scene has started");
    }
}

/// Play pressed on a song whose one instrument is a plugin synth, the Engine of every other track Off: the plugin plays
/// the song's notes (4811 A).
#[test]
fn play_on_a_song_whose_one_instrument_is_a_plugin_synth_is_heard() {
    let folder = test_folder();
    find_test_plugins_in(folder.clone());
    let mut document = set_with_synth();
    let song = document.current_song_name().to_string();
    let turn_off = |held: &mut Instrument| held.set(&SOUND_ENGINE, Some(SoundEngine::Off));
    document.change_set(|setlist| {
        let held = setlist.song_mut(&song).expect("the current song");
        let mut others = held.track_ids();
        others.retain(|track| held.track_name(*track) != TEST_TRACK);
        for track in others {
            held.change_instrument(track, turn_off).expect("the track's Engine is Off");
        }
    });
    let mut reader = UiDescriptionReader::of(window_on(document));
    reader.send(choose(Command::Play));
    assert_eq!(reader.subwindow_title(), None, "Play is not refused");
    wait_for_pitches(&mut reader, &folder, (0, MORE_NOTES));
}

/// Play pressed as a set with a plugin track has just opened: Play is lit and the track's light shows the turning mark
/// while the plugin loads, and the plugin then plays the song from its first notes.
#[test]
fn play_waits_for_a_plugin_that_loads_and_then_the_song_starts_with_it() {
    let folder = test_folder();
    find_test_plugins_in(folder.clone());
    let mut reader = UiDescriptionReader::of(window_on(set_with_synth()));
    reader.send(choose(Command::Play));
    let play = reader.button(KeyRegion::TopBar, Command::Play).map(|button| button.availability);
    assert_eq!(play, Some(Availability::Active), "Play is lit");
    assert!(is_a_light_loading(&mut reader), "the track's light shows the turning mark");
    assert!(received_notes(&folder).is_empty(), "nothing plays yet");
    wait_for_pitches(&mut reader, &folder, (0, MORE_NOTES));
    assert!(!is_a_light_loading(&mut reader), "the plugin has loaded");
    let (as_picked, as_opened) = (1, 1);
    assert_eq!(load_count(&folder, TestPluginKind::Synth), as_picked + as_opened);
}

/// A window with the test effect of a folder loaded in an FX slot of the tests' track, among the plugins found already.
fn on_loaded_effect() -> UiDescriptionReader {
    let mut reader = on_plugin_effect_in(FROM_SLOT);
    pick(&mut reader, TestPluginKind::Effect.name());
    wait_for_load(&mut reader);
    reader
}

/// A plugin effect dragged onto another FX slot of its track stays loaded there, and so at Undo and Redo of that, and
/// as its song is renamed after: Open can be pressed at once, and the plugin was loaded once.
#[test]
fn a_plugin_effect_stays_loaded_as_it_moves_to_another_slot_and_its_song_is_renamed() {
    let folder = test_folder();
    find_test_plugins_in(folder.clone());
    let mut reader = on_loaded_effect();
    drag_slot(&mut reader, FROM_SLOT, ONTO_SLOT);
    check_through_undo_and_redo(&mut reader, |reader, step| {
        let tile = slot(reader, if step == "Undo" { FROM_SLOT } else { ONTO_SLOT });
        assert!(reader.click_place(&tile, UiClickCount::Single), "the slot is shown");
        assert_eq!(open_availability(reader), Some(Availability::Enabled), "Open, {step}");
        assert_eq!(load_count(&folder, TestPluginKind::Effect), 1, "loaded once, {step}");
    });
    rename_song(&mut reader);
    check_through_undo_and_redo(&mut reader, |_, step| {
        let count = load_count(&folder, TestPluginKind::Effect);
        assert_eq!(count, 1, "loaded once, the song renamed, {step}");
    });
}

/// Undo of a plugin effect's pick unloads it, its window no longer to be opened; Redo loads it again.
#[test]
fn undo_of_a_plugin_effects_pick_unloads_it_and_redo_loads_it_again() {
    let folder = test_folder();
    find_test_plugins_in(folder.clone());
    let mut reader = on_loaded_effect();
    reader.press(UNDO_KEY);
    reader.tick();
    reader.read();
    assert_eq!(open_availability(&reader), Some(Availability::Disabled), "the plugin is unloaded");
    reader.send(choose(Command::Redo));
    reader.tick();
    reader.read();
    assert!(is_open_loading(&reader), "Redo loads it again");
    wait_for_load(&mut reader);
    let (at_the_pick, at_redo) = (1, 1);
    assert_eq!(load_count(&folder, TestPluginKind::Effect), at_the_pick + at_redo);
}

/// Another synth picked on a plugin track that plays: the first one plays until the other has loaded, then is unloaded,
/// the notes going to the other alone.
#[test]
fn a_plugin_changed_to_another_is_unloaded_once_the_other_has_loaded() {
    let folder = test_folder();
    find_test_plugins_in(folder.clone());
    let other_folder = folder.join(OTHER_FOLDER);
    let made = make_bundle(&other_folder, TestPluginKind::Synth, ModuleInfo::Written);
    std::fs::rename(made, other_folder.join(OTHER_SYNTH_BUNDLE)).expect("the bundle is renamed");
    find_plugins_in(vec![folder.clone(), other_folder.clone()]);
    offer_installed_plugins();
    let mut reader = on_plugin_engine_of_plugins_found();
    pick(&mut reader, TestPluginKind::Synth.name());
    wait_for_load(&mut reader);
    reader.tick();
    reader.send(choose(Command::Play));
    wait_for_pitches(&mut reader, &folder, (0, MORE_NOTES));
    pause_loading(&other_folder);
    pick(&mut reader, OTHER_SYNTH);
    let played = received_notes(&folder).len();
    wait_for_pitches(&mut reader, &folder, (played, MORE_NOTES));
    assert!(is_open_loading(&reader), "the first synth plays while the other loads");
    resume_loading(&other_folder);
    wait_for_load(&mut reader);
    assert_eq!(reader.value(MSG_PLUGIN_LABEL), Some(OTHER_SYNTH));
    reader.tick();
    let received = received_notes(&folder).len();
    wait_for_pitches(&mut reader, &other_folder, (0, MORE_NOTES));
    assert_eq!(received_notes(&folder).len(), received, "the first synth receives no more notes");
}
