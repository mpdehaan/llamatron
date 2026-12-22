// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Presets tab of a track's Instrument page: where it stands and what it opens on; a MIDI keyboard's keys playing
//! the preset chosen while the set stays as it is; Apply loading the whole sound as one undo step; leaving the tab
//! changing nothing; and what a drum voice's and a kit's track are offered.

use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_midi::{NOTE_OFF, NOTE_ON};
use llamatron_model::commands::command::Command;
use llamatron_model::objects::instrument::{Instrument, SOUND};
use llamatron_model::objects::setlist::Setlist;
use llamatron_model::objects::song::NewTrack;
use llamatron_model::objects::track_type::TrackType;
use llamatron_playback::realtime::held_keys::{HeldKeys, KeysInstrument};
use llamatron_playback::realtime::keyboard::KeyMessage;
use llamatron_playback::realtime::preview::PreviewSource;
use llamatron_session::input::key::Key;
use llamatron_session::navigation::KeyRegion;
use llamatron_strings::labels::MSG_MIDI_ENGINE;
use llamatron_strings::synths::{
    MSG_INSTRUMENT_SETTINGS_TAB, MSG_OSCILLATORS_TAB, MSG_PART_TYPE_LABEL, MSG_PRESETS_TAB,
    MSG_PRESET_LABEL,
};
use llamatron_strings::text::window::ActionTitle;

use crate::testing::constants::{ENGINE_FIELD, KIT_TRACK, REDO_KEY, TEST_TRACK, UNDO_KEY};
use crate::testing::{subwindow_list, test_window, UiDescriptionReader};
use crate::window::input::UiClickCount;
use crate::window::tests::choose;
use crate::window::UiWindow;

/// The synth the tests choose, and a preset of it that is not its first.
const SID_NAME: &str = "SID";
const SID_PRESET: &str = "Pulse arpeggio";
/// What the status says once that preset is loaded.
const SID_PRESET_LOADED: &str = "loaded preset (SID: Pulse arpeggio)";
/// The synths a drum voice's track and a kit's are offered, by name.
const DRUM_VOICE_SYNTHS: [&str; 2] = ["Glitch1 (Voice)", "MechaDrum (Voice)"];
const KIT_SYNTHS: [&str; 1] = ["MechaDrum (Kit)"];
/// The headings a drum voice's presets stand under, and how many presets stand under them.
const DRUM_HEADINGS: [&str; 9] =
    ["Kick", "Snare", "Closed hat", "Open hat", "Clap", "Tom", "Rim", "Cowbell", "Karplus"];
const DRUM_PRESETS: usize = 34;
/// A name that only the presets of the last heading hold.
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
/// The keys that listen to what the page shows and open an instrument's Keyswitch Map.
const LISTEN_KEY: Key = Key::Character('l');
const KEYSWITCH_MAP_KEY: Key = Key::Character('k');
/// The key a keyboard plays, and how hard it is struck.
const NOTE: u8 = 60;
const VELOCITY: u8 = 100;

/// A track's Presets tab opened in a window, by clicks.
fn on_presets_of(window: UiWindow, track: &str) -> UiDescriptionReader {
    let mut reader = UiDescriptionReader::of(window);
    assert!(reader.open_instrument(track), "the track's Instrument page opens");
    assert!(reader.click(MSG_PRESETS_TAB, UiClickCount::Single), "it has a Presets tab");
    reader
}

/// The Presets tab of the tests' set's melodic track.
fn on_presets() -> UiDescriptionReader {
    on_presets_of(test_window(), TEST_TRACK)
}

/// A choice made in a field's dropdown, by a click on the field and one on the choice's row.
fn choose_in(reader: &mut UiDescriptionReader, field: &str, choice: &str) {
    assert!(reader.click(field, UiClickCount::Single), "{field}'s dropdown opens");
    assert!(reader.click_subwindow_row(choice), "{choice} is offered");
}

/// The Presets tab of the melodic track with SID's preset chosen on it.
fn on_sid_preset() -> UiDescriptionReader {
    let mut reader = on_presets();
    choose_in(&mut reader, MSG_PART_TYPE_LABEL, SID_NAME);
    choose_in(&mut reader, MSG_PRESET_LABEL, SID_PRESET);
    reader
}

/// What the keyboard's keys sound on the page shown.
fn keys(reader: &UiDescriptionReader) -> KeysInstrument {
    reader.window().session.keys_instrument().expect("the keys sound the track's instrument")
}

/// The name of the preset the keyboard's keys sound, none where they sound the track's own sound.
fn sounded_preset(reader: &UiDescriptionReader) -> Option<&'static str> {
    keys(reader).preset.map(|preset| preset.name())
}

/// The whole sound of the preset the tab has chosen, as the set's file writes one.
fn chosen_sound(reader: &UiDescriptionReader) -> Option<Data> {
    keys(reader).preset.map(|preset| preset.sound().to_data())
}

/// The whole sound of the track's instrument, as the set's file writes one.
fn own_sound(reader: &UiDescriptionReader) -> Option<Data> {
    instrument(reader).1.own(&SOUND).map(|sound| sound.to_data())
}

/// The instrument the track of the tests' page plays, by its key and as the set holds it.
fn instrument(reader: &UiDescriptionReader) -> (String, Instrument) {
    let session = &reader.window().session;
    let key = session.sounding_instrument().expect("the Instrument page is shown");
    let instrument = session.document.setlist().instrument(&key).expect("the set holds it");
    (key.clone(), instrument.clone())
}

/// The synth the track of the tests' page plays, as its Oscillators tab names it, the Presets tab shown again after.
fn played_synth(reader: &mut UiDescriptionReader) -> String {
    assert!(reader.click(MSG_OSCILLATORS_TAB, UiClickCount::Single));
    let synth = reader.value(MSG_PART_TYPE_LABEL).expect("the tab names the synth").to_string();
    assert!(reader.click(MSG_PRESETS_TAB, UiClickCount::Single));
    synth
}

/// The first preset Preset's dropdown lists for the synth chosen.
fn first_offered(reader: &mut UiDescriptionReader) -> String {
    assert!(reader.click(MSG_PRESET_LABEL, UiClickCount::Single));
    let first = reader.subwindow_rows().into_iter().next().expect("presets are offered");
    reader.press(Key::Escape);
    first
}

/// What the tab shows in its two fields.
fn shown(reader: &UiDescriptionReader) -> (&str, &str) {
    let value = |field| reader.value(field).expect("the tab has the field");
    (value(MSG_PART_TYPE_LABEL), value(MSG_PRESET_LABEL))
}

/// The set, its undo steps and whether it has unsaved changes.
fn set_state(reader: &UiDescriptionReader) -> (Setlist, u64, bool) {
    let document = &reader.window().session.document;
    (document.setlist().clone(), document.undo_step_count(), document.is_dirty())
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

/// The tab stands in a group of its own between Instrument Settings and Oscillators, on a built-in synth alone.
#[test]
fn the_presets_tab_stands_between_the_settings_and_the_oscillators_of_a_built_in_synth_alone() {
    let mut reader = on_presets();
    let titles = reader.tab_titles();
    let first = [MSG_INSTRUMENT_SETTINGS_TAB, MSG_PRESETS_TAB, MSG_OSCILLATORS_TAB];
    assert_eq!(titles[..first.len()], first);
    assert_eq!(reader.tab_groups()[1], [MSG_PRESETS_TAB], "in a group of its own");
    assert!(reader.click(MSG_INSTRUMENT_SETTINGS_TAB, UiClickCount::Single));
    choose_in(&mut reader, ENGINE_FIELD, MSG_MIDI_ENGINE);
    assert!(!reader.tab_titles().contains(&MSG_PRESETS_TAB.to_string()), "not on MIDI's");
}

/// Type opens on the synth the track plays and Preset on its first; another Type moves Preset to that synth's first,
/// and a step of either field goes on in its dropdown's order.
#[test]
fn type_opens_on_the_tracks_synth_and_another_type_moves_preset_to_its_first() {
    let mut reader = on_presets();
    let plays = played_synth(&mut reader);
    let first = first_offered(&mut reader);
    assert_eq!(shown(&reader), (plays.as_str(), first.as_str()));
    choose_in(&mut reader, MSG_PART_TYPE_LABEL, SID_NAME);
    let first_of_sid = first_offered(&mut reader);
    assert_eq!(shown(&reader), (SID_NAME, first_of_sid.as_str()));
    choose_in(&mut reader, MSG_PRESET_LABEL, SID_PRESET);
    assert_eq!(shown(&reader), (SID_NAME, SID_PRESET));
    choose_in(&mut reader, MSG_PART_TYPE_LABEL, SID_NAME);
    assert_eq!(shown(&reader), (SID_NAME, SID_PRESET), "the same Type moves nothing");
    choose_in(&mut reader, MSG_PART_TYPE_LABEL, &plays);
    assert_eq!(shown(&reader), (plays.as_str(), first.as_str()));
}

/// A key plays the preset chosen, its effects and all, exactly as the track plays once Apply has loaded it; the set
/// has nothing to undo or save, and a song playing goes on.
#[test]
fn a_midi_key_plays_the_preset_chosen_and_the_set_and_the_song_go_on_as_they_were() {
    let mut reader = on_presets();
    reader.send(choose(Command::Play));
    let before = set_state(&reader);
    choose_in(&mut reader, MSG_PART_TYPE_LABEL, SID_NAME);
    choose_in(&mut reader, MSG_PRESET_LABEL, SID_PRESET);
    reader.take_midi_key(key(NOTE_ON, VELOCITY));
    let playback = &reader.window().session.playback;
    assert_eq!(playback.held_keys().sounding().len(), 1, "the key sounds");
    let heard = playback.held_keys().sent_sound().cloned();
    assert!(playback.is_song_playing(), "the song goes on");
    assert_eq!(set_state(&reader), before, "the set is as it was");
    reader.take_midi_key(key(NOTE_OFF, 0));
    reader.click_button(KeyRegion::PageButtons, Command::Apply);
    let session = &reader.window().session;
    let listened = session.keys_instrument().expect("the track's instrument").listened;
    let own = KeysInstrument { listened, preset: None };
    let loaded = HeldKeys::sound(&session.document, &own);
    assert!(heard.is_some(), "a built-in sound was sent");
    assert_eq!(heard, loaded, "the key played the sound Apply loads");
}

/// Off the Presets tab a key plays the track's own sound again.
#[test]
fn a_midi_key_plays_the_tracks_own_sound_on_every_other_tab() {
    let mut reader = on_sid_preset();
    assert_eq!(sounded_preset(&reader), Some(SID_PRESET));
    assert!(reader.click(MSG_OSCILLATORS_TAB, UiClickCount::Single));
    assert_eq!(sounded_preset(&reader), None);
}

/// Apply replaces the whole sound, the rest of the instrument and of the set as they were, says so in the status, and
/// is one step of undo.
#[test]
fn apply_loads_the_whole_sound_and_nothing_else_as_one_undo_step() {
    let mut reader = on_sid_preset();
    let chosen = chosen_sound(&reader);
    let (before, steps, _) = set_state(&reader);
    let (key, held) = instrument(&reader);
    reader.click_button(KeyRegion::PageButtons, Command::Apply);
    let told = reader.status().map(|status| (status.text.as_str(), status.is_refusal));
    assert_eq!(told, Some((SID_PRESET_LOADED, false)));
    assert_eq!(own_sound(&reader), chosen, "the whole sound");
    let (mut rest, after, is_dirty) = set_state(&reader);
    let own_sound = held.own(&SOUND);
    rest.change_instrument(&key, |loaded| loaded.set(&SOUND, own_sound)).expect("its own sound");
    assert_eq!(rest, before, "nothing but the sound changed");
    assert_eq!((after, is_dirty), (steps + 1, true), "one undo step, to save");
    assert_eq!(shown(&reader), (SID_NAME, SID_PRESET), "the tab goes on showing it");
    reader.press(UNDO_KEY);
    assert_eq!(set_state(&reader).0, before, "one undo brings the old sound back whole");
}

/// Ctrl+Z on the tab takes back the choices made there, one at a time, and Ctrl+Y makes them again, the set as it was;
/// once Apply has loaded a preset, Ctrl+Z takes it out of the set and leaves the choice, but for a choice made after,
/// which it takes back first.
#[test]
fn undo_on_the_tab_takes_back_each_choice_and_after_apply_the_preset_loaded() {
    let mut reader = on_presets();
    let opened = {
        let (synth, preset) = shown(&reader);
        (synth.to_string(), preset.to_string())
    };
    choose_in(&mut reader, MSG_PART_TYPE_LABEL, SID_NAME);
    let first_of_sid = first_offered(&mut reader);
    choose_in(&mut reader, MSG_PRESET_LABEL, SID_PRESET);
    let (before, own) = (set_state(&reader), own_sound(&reader));
    reader.press(UNDO_KEY);
    assert_eq!(shown(&reader), (SID_NAME, first_of_sid.as_str()), "the preset taken back");
    reader.press(UNDO_KEY);
    assert_eq!(shown(&reader), (opened.0.as_str(), opened.1.as_str()), "and the Type");
    reader.press(REDO_KEY);
    reader.press(REDO_KEY);
    assert_eq!(shown(&reader), (SID_NAME, SID_PRESET), "both made again");
    assert_eq!(set_state(&reader), before, "the set is as it was");

    reader.click_button(KeyRegion::PageButtons, Command::Apply);
    let loaded = own_sound(&reader);
    reader.press(UNDO_KEY);
    assert_eq!(own_sound(&reader), own, "the preset loaded is out of the set");
    assert_eq!(shown(&reader), (SID_NAME, SID_PRESET), "the choice stays");
    reader.press(REDO_KEY);
    assert_eq!(own_sound(&reader), loaded, "and loaded again");
    choose_in(&mut reader, MSG_PRESET_LABEL, &first_of_sid);
    reader.press(UNDO_KEY);
    assert_eq!((shown(&reader), own_sound(&reader)), ((SID_NAME, SID_PRESET), loaded));
    reader.press(UNDO_KEY);
    assert_eq!(own_sound(&reader), own, "then the preset loaded");
}

/// An undo of the set on the tab that takes the built-in synth away takes the tab and its Apply with it.
#[test]
fn an_undo_that_takes_the_synth_away_leaves_no_apply() {
    let mut reader = on_presets();
    assert!(reader.click(MSG_INSTRUMENT_SETTINGS_TAB, UiClickCount::Single));
    let engine = reader.value(ENGINE_FIELD).expect("the Engine").to_string();
    choose_in(&mut reader, ENGINE_FIELD, MSG_MIDI_ENGINE);
    choose_in(&mut reader, ENGINE_FIELD, &engine);
    assert!(reader.click(MSG_PRESETS_TAB, UiClickCount::Single));
    assert_eq!(reader.page_buttons(), [Command::Apply]);
    reader.press(UNDO_KEY);
    assert!(!reader.tab_titles().contains(&MSG_PRESETS_TAB.to_string()), "no Presets tab");
    assert!(!reader.page_buttons().contains(&Command::Apply), "and no Apply");
}

/// The preset an instrument's Listen plays, by its name; none where the instrument's own sound plays.
fn listened_preset(reader: &UiDescriptionReader) -> Option<&'static str> {
    match reader.window().session.playback.preview().playing() {
        Some(PreviewSource::Instrument(listened)) => listened.preset.map(|preset| preset.name()),
        other => panic!("an instrument's Listen plays, not {other:?}"),
    }
}

/// L plays the preset chosen before Apply, the set unchanged; another preset chosen plays in its place, the track's own
/// sound once the tab is left, and L again ends it.
#[test]
fn listen_plays_the_preset_chosen_and_the_set_is_as_it_was() {
    let mut reader = on_sid_preset();
    let before = set_state(&reader);
    reader.press(LISTEN_KEY);
    assert_eq!(listened_preset(&reader), Some(SID_PRESET));
    assert_eq!(set_state(&reader), before, "nothing to undo or save");
    let first = first_offered(&mut reader);
    choose_in(&mut reader, MSG_PRESET_LABEL, &first);
    reader.tick();
    assert_eq!(listened_preset(&reader), Some(first.as_str()), "the preset now chosen");
    assert!(reader.click(MSG_OSCILLATORS_TAB, UiClickCount::Single));
    reader.tick();
    assert_eq!(listened_preset(&reader), None, "the track's own sound");
    reader.press(LISTEN_KEY);
    assert!(!reader.window().is_playing(), "L again ends it");
}

/// The key line names no Keyswitch map on the tab, as a preset has none, and its key opens nothing there; the other tabs
/// offer the map.
#[test]
fn the_presets_tab_offers_no_keyswitch_map() {
    let mut reader = on_sid_preset();
    let titles: Vec<&str> = reader.legend_entries().into_iter().map(|(_, title)| title).collect();
    assert!(!titles.contains(&ActionTitle::KEYSWITCH_MAP), "{titles:?}");
    reader.press(KEYSWITCH_MAP_KEY);
    assert_eq!(reader.subwindow_title(), None, "K opens no Keyswitch Map");
    assert!(reader.click(MSG_OSCILLATORS_TAB, UiClickCount::Single));
    reader.press(KEYSWITCH_MAP_KEY);
    assert!(reader.is_subwindow_open(), "K opens it on every other tab");
}

/// Down from the tab's last field reaches Apply, its only button beside those of the track itself, and ENTER presses
/// it.
#[test]
fn enter_on_apply_loads_the_preset_and_no_button_there_listens() {
    let mut reader = on_sid_preset();
    let chosen = chosen_sound(&reader);
    let buttons = reader.page_buttons();
    assert_eq!(buttons.first(), Some(&Command::Apply));
    for absent in [Command::PreviewPattern, Command::KeyswitchMap, Command::Listen, Command::Stop] {
        assert!(!buttons.contains(&absent), "{absent:?} is not on the Presets tab");
    }
    assert!(reader.move_to(MSG_PRESET_LABEL));
    reader.press(Key::Down);
    reader.press(Key::Enter);
    assert_eq!(own_sound(&reader), chosen);
    assert!(reader.click(MSG_OSCILLATORS_TAB, UiClickCount::Single));
    assert!(reader.page_buttons().contains(&Command::Listen), "the other tabs keep theirs");
}

/// Leaving the tab without Apply changes nothing, and the tab opens again on the synth the track plays.
#[test]
fn leaving_the_presets_tab_without_apply_changes_nothing() {
    let mut reader = on_presets();
    let before = set_state(&reader);
    let (synth, preset) = shown(&reader);
    let (synth, preset) = (synth.to_string(), preset.to_string());
    choose_in(&mut reader, MSG_PART_TYPE_LABEL, SID_NAME);
    choose_in(&mut reader, MSG_PRESET_LABEL, SID_PRESET);
    assert!(reader.click(MSG_OSCILLATORS_TAB, UiClickCount::Single));
    assert_eq!(set_state(&reader), before);
    assert!(reader.click(MSG_PRESETS_TAB, UiClickCount::Single));
    assert_eq!(shown(&reader), (synth.as_str(), preset.as_str()));
}

/// A drum voice's track is offered the synths of one drum, and MechaDrum's single drums under their headings, which a
/// search narrows with the rows under them.
#[test]
fn a_drum_voices_track_is_offered_single_drums_under_headings() {
    let mut reader = on_presets_of(with_a_drum_track(), DRUM_TRACK);
    assert!(reader.click(MSG_PART_TYPE_LABEL, UiClickCount::Single));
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
    let mut reader = on_presets_of(test_window(), KIT_TRACK);
    assert!(reader.click(MSG_PART_TYPE_LABEL, UiClickCount::Single));
    assert_eq!(reader.subwindow_rows(), KIT_SYNTHS);
    reader.press(Key::Escape);
    assert!(reader.click(MSG_PRESET_LABEL, UiClickCount::Single));
    assert_eq!(reader.subwindow_rows(), KIT_PRESETS);
}
