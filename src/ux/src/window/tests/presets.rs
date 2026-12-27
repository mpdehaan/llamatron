// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Engine, Type and Preset, on the line above the tiles of a track's Instrument page: a preset chosen loads its whole
//! sound at once, what plays goes on in the new sound, undo gives back the sound before each choice, Preset is blank once
//! a setting differs, another Type loads its first preset, and the choices of a drum's and a kit's track.

use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_midi::{NOTE_OFF, NOTE_ON};
use llamatron_model::commands::command::Command;
use llamatron_model::objects::instrument::owner::InstrumentOwner;
use llamatron_model::objects::instrument::{Instrument, SOUND};
use llamatron_model::objects::setlist::Setlist;
use llamatron_model::objects::song::NewTrack;
use llamatron_model::objects::track_type::TrackType;
use llamatron_playback::realtime::keyboard::KeyMessage;
use llamatron_playback::realtime::keys::{KeyEngine, Keys};
use llamatron_session::input::key::Key;
use llamatron_strings::labels::MSG_MIDI_ENGINE;
use llamatron_strings::synths::{
    MSG_DEVICE_LABEL, MSG_FILTER_TAB, MSG_PART_TYPE_LABEL, MSG_PRESET_LABEL,
};

use crate::testing::constants::{ENGINE_FIELD, KIT_TRACK, REDO_KEY, TEST_TRACK, UNDO_KEY};
use crate::testing::{subwindow_list, test_window, UiDescriptionReader};
use crate::window::input::UiClickCount;
use crate::window::tests::choose;
use crate::window::tests::part_types::on_a_tuned_oh3;
use crate::window::UiWindow;

/// The synth the tests choose, and a preset of it that is not its first.
const SID_NAME: &str = "SID";
const SID_PRESET: &str = "Pulse arpeggio";
/// A setting of the filter's, whose step makes the sound no preset's.
const CUTOFF: &str = "Cutoff";
/// The synths a drum's track and a kit's are offered, by name.
const DRUM_VOICE_SYNTHS: [&str; 2] = ["Glitch1 (Voice)", "MechaDrum (Voice)"];
const KIT_SYNTHS: [&str; 1] = ["MechaDrum (Kit)"];
/// The headings a drum's presets are listed under, and how many presets there are under them.
const DRUM_HEADINGS: [&str; 9] =
    ["Kick", "Snare", "Closed hat", "Open hat", "Clap", "Tom", "Rim", "Cowbell", "Karplus"];
const DRUM_PRESETS: usize = 34;
/// A name that only the presets of the last heading contain.
const SEARCHED_DRUM: &str = "Karplus";
const KIT_PRESETS: [&str; 8] = [
    "Kit",
    "House kit",
    "Techno kit",
    "Electro kit",
    "Hip hop kit",
    "Pop kit",
    "Soft kit",
    "Glitch kit",
];
/// The track of one drum the tests add.
const DRUM_TRACK: &str = "one drum";
const LISTEN_KEY: Key = Key::Character('l');
const STEP_UP: Key = Key::Character(']');
const STEP_DOWN: Key = Key::Character('[');
/// The key a keyboard plays, and how hard it is struck.
const NOTE: u8 = 60;
const VELOCITY: u8 = 100;
/// How many presets after the first a test steps to, and how many it chooses in the dropdown.
const STEPPED: usize = 3;
const CHOSEN: usize = 2;

/// A track's Instrument page opened in a window, by clicks.
fn on_page_of(window: UiWindow, track: &str) -> UiDescriptionReader {
    let mut reader = UiDescriptionReader::of(window);
    assert!(reader.open_instrument(track), "the track's Instrument page opens");
    reader
}

/// The Instrument page of the tests' set's melodic track.
fn on_page() -> UiDescriptionReader {
    on_page_of(test_window(), TEST_TRACK)
}

/// The dropdown of a field above the tiles opened by a click.
fn open_above(reader: &mut UiDescriptionReader, field: &str) {
    let place = reader.field_place(None, field);
    assert!(reader.click_place(&place, UiClickCount::Single), "{field}'s dropdown opens");
}

/// A choice made in the dropdown of a field above the tiles, by a click on the field and one on the choice's row.
pub(super) fn choose_in(reader: &mut UiDescriptionReader, field: &str, choice: &str) {
    open_above(reader, field);
    assert!(reader.click_subwindow_row(choice), "{choice} is offered");
}

/// The melodic track's page with SID chosen as its Type.
fn on_sid() -> UiDescriptionReader {
    let mut reader = on_page();
    choose_in(&mut reader, MSG_PART_TYPE_LABEL, SID_NAME);
    reader
}

/// The names Preset's dropdown lists for the Type chosen.
fn offered(reader: &mut UiDescriptionReader) -> Vec<String> {
    open_above(reader, MSG_PRESET_LABEL);
    let names = reader.subwindow_rows();
    reader.press(Key::Escape);
    names
}

/// What Type and Preset show.
fn shown(reader: &UiDescriptionReader) -> (&str, &str) {
    let value = |field| reader.value(field).expect("the page shows the field");
    (value(MSG_PART_TYPE_LABEL), value(MSG_PRESET_LABEL))
}

/// The instrument the page shows, by its key and as the set has it.
fn instrument(reader: &UiDescriptionReader) -> (String, Instrument) {
    let session = &reader.window().session;
    let key = session.sounding_instrument().expect("the Instrument page is shown");
    let instrument = session.document.setlist().instrument(&key).expect("the set has it");
    (key.clone(), instrument.clone())
}

/// The whole sound of the instrument, as the set's file writes one.
pub(super) fn own_sound(reader: &UiDescriptionReader) -> Option<Data> {
    instrument(reader).1.own(&SOUND).map(|sound| sound.to_data())
}

/// The set and its undo steps.
fn set_state(reader: &UiDescriptionReader) -> (Setlist, u64) {
    let document = &reader.window().session.document;
    (document.setlist().clone(), document.undo_step_count())
}

/// A key of the keyboard pressed or let go.
fn key(status: u8, velocity: u8) -> KeyMessage {
    KeyMessage::from_bytes(&[status, NOTE, velocity]).expect("a key's message")
}

/// The groups of the open dropdown's rows, each by its heading with the names of its rows.
fn groups(reader: &UiDescriptionReader) -> Vec<(Option<String>, Vec<String>)> {
    let list = reader.subwindow().and_then(subwindow_list).expect("a dropdown is open");
    let mut groups: Vec<(Option<String>, Vec<String>)> = Vec::new();
    for row in &list.rows {
        let name = row.name().to_string();
        match groups.last_mut() {
            Some((_, names)) if row.heading.is_none() => names.push(name),
            _ => groups.push((row.heading.clone(), vec![name])),
        }
    }
    groups
}

/// The tests' set with a track of one drum added last.
fn with_a_drum_track() -> UiWindow {
    let mut window = test_window();
    let added = window.session.edit(|scope, _| {
        let track = NewTrack { place: None, name: DRUM_TRACK, kind: TrackType::Drum };
        let instrument = Instrument::starting(TrackType::Drum);
        Ok(scope.song().map(|song| song.add_track(&track, instrument)))
    });
    added.expect("the track is added").expect("the set has its song");
    window
}

/// The labels of the fields on the line above the tiles, from the left, the buttons there left out.
fn labels_above_tabs(reader: &UiDescriptionReader) -> Vec<String> {
    let page = reader.details().expect("the Instrument page");
    let labels = page.fields_above_tabs().map(|field| field.label.clone());
    labels.filter(|label| !label.is_empty()).collect()
}

/// Engine, Type and Preset are above the tiles of a built-in synth, and Engine and Device above the MIDI engine's
/// settings.
#[test]
fn engine_type_and_preset_are_above_the_tiles_of_a_built_in_synth() {
    let mut reader = on_page();
    let of_a_synth = [ENGINE_FIELD, MSG_PART_TYPE_LABEL, MSG_PRESET_LABEL];
    assert_eq!(labels_above_tabs(&reader), of_a_synth);
    choose_in(&mut reader, ENGINE_FIELD, MSG_MIDI_ENGINE);
    assert_eq!(labels_above_tabs(&reader), [ENGINE_FIELD, MSG_DEVICE_LABEL]);
}

/// A preset chosen loads its whole sound at once, the rest of the instrument and of the set as they were, as one undo
/// step.
#[test]
fn a_preset_chosen_loads_its_whole_sound_and_nothing_else_as_one_undo_step() {
    let mut reader = on_sid();
    let (before, steps) = set_state(&reader);
    let (key, was) = instrument(&reader);
    choose_in(&mut reader, MSG_PRESET_LABEL, SID_PRESET);
    assert_eq!(shown(&reader), (SID_NAME, SID_PRESET));
    let (mut rest, after) = set_state(&reader);
    assert_eq!(after, steps + 1, "one undo step");
    assert_ne!(rest, before, "the sound is loaded");
    rest.change_instrument(&key, |loaded| loaded.set(&SOUND, was.own(&SOUND))).expect("its sound");
    assert_eq!(rest, before, "nothing but the sound changed");
}

/// Another Type loads that type's first preset, and the same Type chosen again changes nothing.
#[test]
fn another_type_loads_its_first_preset() {
    let mut reader = on_sid();
    let first = offered(&mut reader).swap_remove(0);
    assert_eq!(shown(&reader), (SID_NAME, first.as_str()));
    choose_in(&mut reader, MSG_PRESET_LABEL, SID_PRESET);
    let before = own_sound(&reader);
    choose_in(&mut reader, MSG_PART_TYPE_LABEL, SID_NAME);
    assert_eq!(shown(&reader), (SID_NAME, SID_PRESET), "the same Type moves nothing");
    assert_eq!(own_sound(&reader), before);
}

/// `]` pressed on Preset goes through the presets, each loaded at once, and Ctrl+Z after several gives back the sound
/// from before the first; Ctrl+Y loads the last again.
#[test]
fn undo_after_stepping_through_presets_gives_back_the_sound_before_the_first() {
    let mut reader = on_sid();
    let names = offered(&mut reader);
    let before = own_sound(&reader);
    for name in &names[1..=STEPPED] {
        reader.press(STEP_UP);
        assert_eq!(shown(&reader), (SID_NAME, name.as_str()), "] loads the next");
    }
    let last = own_sound(&reader);
    reader.press(UNDO_KEY);
    assert_eq!(own_sound(&reader), before, "one undo for the steps together");
    assert_eq!(shown(&reader), (SID_NAME, names[0].as_str()));
    reader.press(REDO_KEY);
    assert_eq!(own_sound(&reader), last);
}

/// A sound changed by hand comes back whole, every part as it was, once undo takes back the presets gone through with `]`
/// and `[`, and again once it takes back each preset chosen in the dropdown.
#[test]
fn undo_after_presets_gives_back_every_part_changed_by_hand() {
    let mut reader = on_a_tuned_oh3();
    let by_hand = own_sound(&reader);
    let names = offered(&mut reader);
    choose_in(&mut reader, MSG_PRESET_LABEL, &names[0]);
    for step in [STEP_UP, STEP_UP, STEP_DOWN] {
        reader.press(step);
        assert_ne!(own_sound(&reader), by_hand);
    }
    reader.press(UNDO_KEY);
    assert_eq!(shown(&reader).1, names[0], "one undo for the steps together");
    reader.press(UNDO_KEY);
    assert_eq!(own_sound(&reader), by_hand);
    for name in &names[1..=CHOSEN] {
        choose_in(&mut reader, MSG_PRESET_LABEL, name);
    }
    reader.press(UNDO_KEY);
    assert_eq!(shown(&reader).1, names[1], "one undo for each choice");
    reader.press(UNDO_KEY);
    assert_eq!(own_sound(&reader), by_hand);
}

/// A setting changed by hand between presets gone through is an undo step of its own, before it and after it the presets
/// one step together.
#[test]
fn a_setting_changed_between_presets_is_an_undo_step_of_its_own() {
    let mut reader = on_a_tuned_oh3();
    let mut sounds = vec![own_sound(&reader)];
    let step_through = |reader: &mut UiDescriptionReader| {
        let preset = reader.field_place(None, MSG_PRESET_LABEL);
        assert!(reader.click_place(&preset, UiClickCount::Single));
        reader.press(Key::Escape);
        reader.press(STEP_UP);
        reader.press(STEP_UP);
    };
    step_through(&mut reader);
    sounds.push(own_sound(&reader));
    assert!(reader.click(MSG_FILTER_TAB, UiClickCount::Single));
    assert!(reader.click(CUTOFF, UiClickCount::Single));
    reader.press(STEP_DOWN);
    sounds.push(own_sound(&reader));
    step_through(&mut reader);
    assert_ne!(Some(&own_sound(&reader)), sounds.last(), "the presets replace the sound");
    for before in sounds.iter().rev() {
        reader.press(UNDO_KEY);
        assert_eq!(own_sound(&reader), *before);
    }
}

/// Preset is blank once any setting of the sound differs from the preset's, and names it again once undo puts the
/// setting back.
#[test]
fn preset_is_blank_after_any_setting_changes() {
    let mut reader = on_page();
    let first = offered(&mut reader).swap_remove(0);
    choose_in(&mut reader, MSG_PRESET_LABEL, &first);
    assert!(reader.click(MSG_FILTER_TAB, UiClickCount::Single));
    assert!(reader.click(CUTOFF, UiClickCount::Single), "the filter has a Cutoff");
    assert_eq!(reader.value(MSG_PRESET_LABEL), Some(first.as_str()));
    reader.press(STEP_UP);
    assert_eq!(reader.value(MSG_PRESET_LABEL), Some(""), "the sound is no preset's");
    reader.press(UNDO_KEY);
    assert_eq!(reader.value(MSG_PRESET_LABEL), Some(first.as_str()));
}

/// A key pressed after a preset is chosen plays the sound loaded, and a song playing goes on.
#[test]
fn a_midi_key_plays_the_preset_just_chosen_and_the_song_goes_on() {
    let mut reader = on_sid();
    reader.send(choose(Command::Play));
    choose_in(&mut reader, MSG_PRESET_LABEL, SID_PRESET);
    // The song's engine, which the key goes into, hears the edit on the window's next tick, as every edit while it plays.
    reader.tick();
    reader.take_midi_key(key(NOTE_ON, VELOCITY));
    let session = &reader.window().session;
    assert_eq!(session.playback.keys().sounding().len(), 1, "the key sounds");
    assert!(session.playback.is_song_playing(), "the song goes on");
    let listened = session.keys_instrument().expect("the track's instrument");
    let owner = listened.key().and_then(InstrumentOwner::of_key).expect("a track's instrument");
    let loaded = Keys::sound(&session.document, &listened);
    assert!(loaded.is_some(), "a built-in sound");
    let sent = session.playback.key_transport(KeyEngine::Song).sent_sound(owner.track);
    assert_eq!(sent, loaded.as_ref(), "the key plays the sound loaded, in the song's engine");
    reader.take_midi_key(key(NOTE_OFF, 0));
}

/// Listen goes on playing as presets are chosen.
#[test]
fn listen_goes_on_as_another_preset_is_chosen() {
    let mut reader = on_sid();
    reader.press(LISTEN_KEY);
    assert!(reader.window().is_playing(), "L listens");
    choose_in(&mut reader, MSG_PRESET_LABEL, SID_PRESET);
    reader.tick();
    assert!(reader.window().is_playing(), "Listen goes on");
    reader.press(LISTEN_KEY);
    assert!(!reader.window().is_playing(), "L again ends it");
}

/// A drum's track is offered the synths of one drum, and MechaDrum's single drums under their headings, which a search
/// narrows with the rows under them.
#[test]
fn a_drums_track_is_offered_single_drums_under_headings() {
    let mut reader = on_page_of(with_a_drum_track(), DRUM_TRACK);
    open_above(&mut reader, MSG_PART_TYPE_LABEL);
    assert_eq!(reader.subwindow_rows(), DRUM_VOICE_SYNTHS);
    assert!(reader.click_subwindow_row(DRUM_VOICE_SYNTHS[1]));
    assert!(reader.click(MSG_PRESET_LABEL, UiClickCount::Single));
    let every = groups(&reader);
    let headings: Vec<&str> = every.iter().filter_map(|(heading, _)| heading.as_deref()).collect();
    assert_eq!(headings, DRUM_HEADINGS);
    assert_eq!(every.iter().map(|(_, names)| names.len()).sum::<usize>(), DRUM_PRESETS);
    for letter in SEARCHED_DRUM.chars() {
        reader.press(Key::Character(letter));
    }
    assert_eq!(groups(&reader), every[every.len() - 1..], "the last heading alone is left");
}

/// A kit's track is offered the kit alone, and its presets in their order.
#[test]
fn a_kits_track_is_offered_the_kits() {
    let mut reader = on_page_of(test_window(), KIT_TRACK);
    open_above(&mut reader, MSG_PART_TYPE_LABEL);
    assert_eq!(reader.subwindow_rows(), KIT_SYNTHS);
    reader.press(Key::Escape);
    assert_eq!(offered(&mut reader), KIT_PRESETS);
}
