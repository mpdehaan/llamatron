// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A MIDI keyboard's keys, fed as the messages a keyboard sends, no device needed: in the pattern editor each Recording
//! mode on the piano roll, keys held together, a kit pattern, and Recording off; the keys held
//! sounding there with Audition notes on, and always on a track's and a clip's page; and a note written by a key of the
//! computer heard once.

use std::collections::BTreeSet;

use llamatron_core::editing::described::HasSettings as _;
use llamatron_document::testing::fixtures::wizard_song;
use llamatron_document::testing::found::track_named;
use llamatron_document::testing::sets::read_set;
use llamatron_document::testing::test_names::LEAD;
use llamatron_document::Document;
use llamatron_drawing::drawn::Role;
use llamatron_math::Rational;
use llamatron_midi::drums::GmDrum;
use llamatron_midi::{NOTE_OFF, NOTE_ON};
use llamatron_model::commands::command::Command;
use llamatron_model::commands::operation::{Request, Target};
use llamatron_model::file::constants::file_format::SetSectionWords;
use llamatron_model::objects::clip;
use llamatron_model::objects::generators::{arp, timing};
use llamatron_model::objects::ids::ClipId;
use llamatron_model::objects::pattern::kit_rows::kit_rows;
use llamatron_model::objects::pattern::ENTRY_SIZE;
use llamatron_model::objects::scale::new_scale::ADD_SCALE;
use llamatron_model::objects::scene::Scene;
use llamatron_playback::realtime::keyboard::KeyMessage;
use llamatron_playback::realtime::keys::{KeyEngine, SoundingKey};
use llamatron_session::input::key::Key;
use llamatron_session::navigation::KeyRegion;
use llamatron_session::set_session::SetSession;
use llamatron_strings::labels::{
    PageName, MSG_AUDITION_VELOCITY_LABEL, MSG_CHORDS_ENABLED_LABEL, MSG_CONTINUOUS_STEP_RECORDING,
    MSG_CURSOR_RECORDING, MSG_MIDI_RECORDING_LABEL, MSG_RECORDING_OFF, MSG_STEP_RECORDING,
};
use llamatron_strings::messages::MSG_CHORD_NOT_RECOGNIZED;
use llamatron_strings::synths::{
    MSG_ARPEGGIO_LABEL, MSG_CHANNEL_LABEL, MSG_FILTER_TAB, MSG_OSCILLATORS_TAB,
    MSG_PART_TYPE_LABEL, MSG_PREVIEW_WORDS,
};
use llamatron_strings::text::window::ActionTitle;

use super::arpeggio_editor_tests::on_arpeggio_field;
use super::kit_keys_tests::kit;
use super::legend_tests::step_count;
use super::pattern_edits_tests::melodic_pattern;
use super::roll_keys_tests::{cursor_cell, roll_of, roll_with, SHARP_KEY};
use crate::description::details::UiFieldControl;
use crate::testing::constants::{MATRIX_TRACK, TEST_SCENE, TEST_TRACK, UNDO_KEY};
use crate::testing::{window_on, UiDescriptionReader};
use crate::window::input::UiClickCount;
use crate::window::tests::global_window::open_midi_settings;
use crate::window::tests::roll_and_sound::{drawn, TALL_ROOM};
use crate::window::tests::ARRANGE_KEY;

/// The keys played, by their note numbers: middle C, and the E and G above it; and how hard they are struck.
const C: u8 = 60;
const E: u8 = 64;
pub(crate) const G: u8 = 67;
const D: u8 = 62;
/// The Bs near both ends of a keyboard, notes of the test pattern's scale, and the names of their rows.
const HIGHEST_B: u8 = 119;
const HIGHEST_B_ROW: &str = "B7";
const LOWEST_B: u8 = 11;
const LOWEST_B_ROW: &str = "B-2";
const VELOCITY: u8 = 100;
/// How hard a key struck softly is.
const SOFTLY: u8 = 30;
/// The channel the keyboard sends on, counted from 0.
const SENT_CHANNEL: u8 = 0;
/// The key that steps the setting under the cursor up.
const STEP_UP_KEY: Key = Key::Character(']');
/// The first step, and how many steps a note of the tests' Entry size lasts, on a pattern with steps of 1/16.
const FIRST: usize = 1;
const ENTRY: Rational = Rational::from_lowest_terms(1, 4);
const ENTRY_STEPS: usize = 4;

fn struck_so_hard(note: u8, velocity: u8) -> KeyMessage {
    KeyMessage::from_bytes(&[NOTE_ON | SENT_CHANNEL, note, velocity]).expect("a note on")
}

/// A key pressed, as a keyboard sends it.
pub(crate) fn pressed(note: u8) -> KeyMessage {
    struck_so_hard(note, VELOCITY)
}

/// A key let go, as a keyboard sends it.
pub(crate) fn released(note: u8) -> KeyMessage {
    KeyMessage::from_bytes(&[NOTE_OFF | SENT_CHANNEL, note, 0]).expect("a note off")
}

/// Keys pressed together and let go, the first pressed let go first.
fn play(reader: &mut UiDescriptionReader, notes: &[u8]) {
    for note in notes {
        reader.take_midi_key(pressed(*note));
    }
    for note in notes {
        reader.take_midi_key(released(*note));
    }
}

/// A setting of the MIDI input changed in the window Global, which ESC then closes.
fn change_midi_setting(
    reader: &mut UiDescriptionReader,
    label: &str,
    change: impl FnOnce(&mut UiDescriptionReader),
) {
    open_midi_settings(reader);
    reader.move_to(label);
    change(reader);
    reader.press(Key::Escape);
}

fn set_recording(reader: &mut UiDescriptionReader, recording: &str) {
    change_midi_setting(reader, MSG_MIDI_RECORDING_LABEL, |reader| {
        reader.press(Key::Enter);
        reader.click_subwindow_row(recording);
    });
}

fn turn_chords_on(reader: &mut UiDescriptionReader) {
    change_midi_setting(reader, MSG_CHORDS_ENABLED_LABEL, |reader| {
        reader.press(Key::Space);
    });
}

/// The Roll of a pattern with no notes, tall enough for the tests' keys, the cursor on its first step, with the global
/// Recording given; what plays is on a clock that stays where it is, so that a note heard once sounds until Stop.
fn on_recording_roll(recording: &str) -> UiDescriptionReader {
    let mut reader = roll_with(&[], |pattern| Ok(pattern.set(&ENTRY_SIZE, Some(ENTRY))?));
    reader.resize_glass(TALL_ROOM);
    set_recording(&mut reader, recording);
    assert_eq!(cursor_step(&reader), FIRST);
    reader
}

fn cursor_step(reader: &UiDescriptionReader) -> usize {
    cursor_cell(reader).1
}

/// The notes drawn from a step, by their MIDI notes, and how many steps they last.
fn notes_from(reader: &UiDescriptionReader, step: usize) -> Vec<(BTreeSet<i64>, usize)> {
    let from_step = drawn(reader).into_iter().filter(|((first, _), _)| first + FIRST == step);
    from_step.map(|((_, steps), notes)| (notes, steps)).collect()
}

/// Some keys' notes, drawn over so many steps.
fn lasting(keys: &[u8], steps: usize) -> [(BTreeSet<i64>, usize); 1] {
    [(keys.iter().map(|key| i64::from(*key)).collect(), steps)]
}

/// Step-Recording on the piano roll: a key writes a note of the Entry size at the cursor through the pattern's scale once
/// it is let go, as one undo step, and the cursor moves past it.
#[test]
fn step_recording_writes_a_key_as_a_note_of_the_entry_size_and_moves_past_it() {
    let mut reader = on_recording_roll(MSG_STEP_RECORDING);
    let before = reader.saved_set();
    reader.take_midi_key(pressed(C));
    assert_eq!(reader.saved_set(), before, "nothing is written while the key is held");
    reader.take_midi_key(released(C));
    assert_eq!(notes_from(&reader, FIRST), lasting(&[C], ENTRY_STEPS));
    assert_eq!(cursor_step(&reader), FIRST + ENTRY_STEPS, "the cursor moves past the note");
    reader.press(UNDO_KEY);
    assert_eq!(reader.saved_set(), before, "one undo step takes the key back");
}

/// Cursor writes at the cursor and leaves it there.
#[test]
fn cursor_recording_writes_without_moving() {
    let mut reader = on_recording_roll(MSG_CURSOR_RECORDING);
    play(&mut reader, &[E]);
    assert_eq!(notes_from(&reader, FIRST), lasting(&[E], ENTRY_STEPS));
    assert_eq!(cursor_step(&reader), FIRST);
}

/// Recording off, a key writes nothing.
#[test]
fn recording_off_writes_nothing() {
    let mut reader = on_recording_roll(MSG_RECORDING_OFF);
    let before = reader.saved_set();
    play(&mut reader, &[C]);
    assert_eq!(reader.saved_set(), before);
}

/// A key on a channel the set does not hear writes nothing.
#[test]
fn a_key_on_another_channel_writes_nothing() {
    let mut reader = on_recording_roll(MSG_CURSOR_RECORDING);
    change_midi_setting(&mut reader, MSG_CHANNEL_LABEL, |reader| {
        reader.press(STEP_UP_KEY);
        let heard = reader.value(MSG_CHANNEL_LABEL);
        assert_ne!(heard, (SENT_CHANNEL + 1).to_string(), "another channel");
    });
    let before = reader.saved_set();
    play(&mut reader, &[C]);
    assert_eq!(reader.saved_set(), before);
}

/// With Chords enabled, C, E and G held together are written as their chord once all are let go; off, as the first
/// key pressed alone (3497 A).
#[test]
fn keys_held_together_are_written_as_a_chord_only_with_chords_enabled() {
    let mut reader = on_recording_roll(MSG_CURSOR_RECORDING);
    play(&mut reader, &[E, C, G]);
    assert_eq!(notes_from(&reader, FIRST), lasting(&[E], ENTRY_STEPS));
    turn_chords_on(&mut reader);
    play(&mut reader, &[E, C, G]);
    assert_eq!(notes_from(&reader, FIRST), lasting(&[C, E, G], ENTRY_STEPS));
}

/// Keys the Chord row names no chord for are written as the lowest key, the status line saying so.
#[test]
fn a_chord_not_recognized_is_written_as_its_lowest_key() {
    let mut reader = on_recording_roll(MSG_CURSOR_RECORDING);
    turn_chords_on(&mut reader);
    play(&mut reader, &[C, D, E]);
    assert_eq!(notes_from(&reader, FIRST), lasting(&[C], ENTRY_STEPS));
    let said = reader.status().map(|status| status.text.as_str());
    assert_eq!(said, Some(MSG_CHORD_NOT_RECOGNIZED));
}

/// The rows of the piano roll on screen, by their notes' names.
fn rows_on_screen(reader: &UiDescriptionReader) -> Vec<String> {
    reader.pattern_grid().rows().into_iter().map(|(row, _)| row).collect()
}

/// A key played on the piano roll whose row is off screen scrolls the roll until that row is on it, with Recording off
/// and with it on, the cursor staying on its row; a key whose row is on screen scrolls nothing.
#[test]
fn a_key_played_on_the_roll_scrolls_it_until_the_keys_row_is_on_screen() {
    for recording in [MSG_RECORDING_OFF, MSG_CURSOR_RECORDING, MSG_STEP_RECORDING] {
        let mut reader = roll_of(&[]);
        set_recording(&mut reader, recording);
        let (before, row) = (rows_on_screen(&reader), cursor_cell(&reader).0);
        for (note, name) in [(HIGHEST_B, HIGHEST_B_ROW), (LOWEST_B, LOWEST_B_ROW)] {
            let is_shown =
                |reader: &UiDescriptionReader| rows_on_screen(reader).iter().any(|row| row == name);
            assert!(!before.iter().any(|row| row == name), "{name} is off screen: {before:?}");
            reader.take_midi_key(pressed(note));
            assert!(is_shown(&reader), "{name} is shown once played");
            reader.take_midi_key(released(note));
            assert!(is_shown(&reader), "{name} is still shown");
            let after = rows_on_screen(&reader);
            play(&mut reader, &[note]);
            assert_eq!(rows_on_screen(&reader), after, "a row on screen scrolls nothing");
        }
        reader.press(Key::Right);
        assert_eq!(cursor_cell(&reader).0, row, "{recording}: the cursor stays on its row");
    }
}

/// On a kit pattern a key writes nothing.
#[test]
fn a_key_on_a_kit_pattern_writes_nothing() {
    let mut reader = kit();
    set_recording(&mut reader, MSG_CURSOR_RECORDING);
    let before = reader.saved_set();
    play(&mut reader, &[C]);
    assert_eq!(reader.saved_set(), before);
}

/// The clips of a song that play a pattern, in Arrange's order.
fn clips_playing(document: &Document, name: &str) -> Vec<ClipId> {
    let plays = |scene: &Scene| {
        let clips = scene.clip_slots().iter().filter(|(_, clip)| clip.plays_pattern(name));
        clips.map(|(track, _)| ClipId { scene: scene.id(), track: *track }).collect::<Vec<_>>()
    };
    document.song().scenes().iter().flat_map(plays).collect()
}

/// A pattern that a later clip plays in a scale of the clip's own, other than the first clip's: the set, the pattern,
/// and the names of that clip's track and scene.
fn played_in_two_scales() -> (Document, String, (String, String)) {
    let mut adding = SetSession::new(wizard_song());
    let first_scales = adding.document.setlist().names_of(SetSectionWords::SCALES);
    let added = adding.run(&ADD_SCALE, Request::new(Target::Song));
    assert!(added.is_some(), "a scale is added");
    let mut document = adding.document;
    let mut scales = document.setlist().names_of(SetSectionWords::SCALES);
    scales.retain(|scale| !first_scales.contains(scale));
    let name = melodic_pattern(&document);
    let clips = clips_playing(&document, &name);
    assert!(clips.len() > 1, "two clips play the pattern");
    let later = clips[clips.len() - 1];
    let song = document.current_song_name().to_string();
    document.change_set(|set| {
        let song = set.song_mut(&song).expect("the current song");
        let at = song.scene_index(later.scene).expect("the clip's scene");
        let scene = song.scene_mut(at).expect("the clip's scene");
        let clip = scene.clip_slot_mut(later.track).expect("the clip");
        clip.set(&clip::SCALE, Some(scales.remove(0))).expect("a scale of the set");
    });
    let song = document.song();
    let scene = song.scene_name(song.scene_index(later.scene).expect("the clip's scene"));
    let names = (song.track_name(later.track), scene);
    (document, name, names)
}

/// The key C written on the page shown with Cursor recording, on a row: a pattern played in two scales names its rows by
/// their octave and their degree, which for C is another in each scale.
#[track_caller]
fn assert_c_written_on(reader: &mut UiDescriptionReader, row: &str) {
    set_recording(reader, MSG_CURSOR_RECORDING);
    reader.resize_glass(TALL_ROOM);
    let step = cursor_step(reader);
    play(reader, &[C]);
    let notes = reader.pattern_grid().notes(Role::Note);
    let written = notes.into_iter().find(|(_, first, _)| *first == step);
    assert_eq!(written.map(|(row, ..)| row).as_deref(), Some(row));
}

/// The rows of C in C major, its first degree, and in E major, its sixth made flat.
const C_IN_C_MAJOR: &str = "oct3 1";
const C_IN_E_MAJOR: &str = "oct2 6";

#[test]
fn a_key_is_written_and_its_note_heard_in_the_scale_of_the_clip_whose_page_shows_the_pattern() {
    let (document, _, (track, scene)) = played_in_two_scales();
    let mut reader = UiDescriptionReader::of(window_on(document));
    reader.click_cell(&track, &scene, UiClickCount::Double);
    assert_c_written_on(&mut reader, C_IN_C_MAJOR);
    let step = cursor_step(&reader);
    reader.click_step(C_IN_C_MAJOR, step, UiClickCount::Single);
    reader.press(SHARP_KEY);
    let c_sharp = i64::from(C) + 1;
    assert_eq!(reader.heard_midi_note(), c_sharp, "the note made sharp");
}

/// A pattern's editor opened from the sidebar writes a key in the scale of the first clip playing the pattern in
/// Arrange's order.
#[test]
fn a_key_is_written_in_the_first_clips_scale_where_the_editor_was_opened_from_the_sidebar() {
    let (document, name, _) = played_in_two_scales();
    let mut reader = UiDescriptionReader::of(window_on(document));
    reader.open_pattern(&name);
    assert_c_written_on(&mut reader, C_IN_E_MAJOR);
}

/// A key as it sounds, struck at the tests' velocity.
fn struck(note: u8) -> SoundingKey {
    SoundingKey { note, velocity: VELOCITY }
}

/// A key struck softly sounds at Audition velocity, which the global settings start at, whatever it was struck at
/// (3556 A).
#[test]
fn a_key_held_sounds_at_audition_velocity_where_it_is_set() {
    let mut reader = roll_of(&[]);
    change_midi_setting(&mut reader, MSG_AUDITION_VELOCITY_LABEL, |reader| {
        assert_eq!(reader.value(MSG_AUDITION_VELOCITY_LABEL), VELOCITY.to_string());
    });
    reader.take_midi_key(struck_so_hard(C, SOFTLY));
    assert_eq!(reader.sounding_keys(), [struck(C)]);
}

/// In the pattern editor, with Recording off and Audition velocity cleared, a key held sounds from its press, as hard
/// as it was struck, until it is let go, writing nothing (MIDI-1.10, 1.16).
#[test]
fn a_key_held_in_the_pattern_editor_sounds_until_it_is_let_go_at_its_velocity() {
    let mut reader = roll_of(&[]);
    change_midi_setting(&mut reader, MSG_AUDITION_VELOCITY_LABEL, |reader| {
        reader.press(Key::Backspace);
    });
    let before = reader.saved_set();
    reader.take_midi_key(struck_so_hard(C, SOFTLY));
    assert_eq!(reader.sounding_keys(), [SoundingKey { note: C, velocity: SOFTLY }]);
    reader.take_midi_key(released(C));
    assert!(reader.sounding_keys().is_empty(), "the key let go ends");
    assert_eq!(reader.saved_set(), before, "nothing is written");
}

/// With Chords enabled off, every key held still sounds, whatever they make, though only the first is written
/// (MIDI-1.11, 1.13).
#[test]
fn every_key_held_sounds_whatever_they_make() {
    let mut reader = on_recording_roll(MSG_CURSOR_RECORDING);
    for note in [C, D, E] {
        reader.take_midi_key(pressed(note));
    }
    assert_eq!(reader.sounding_keys(), [struck(C), struck(D), struck(E)]);
    reader.take_midi_key(released(D));
    assert_eq!(reader.sounding_keys(), [struck(C), struck(E)], "only the key let go ends");
}

/// With the global Audition notes off, a key held in the pattern editor sounds nothing, though it is still written
/// (MIDI-1.15).
#[test]
fn with_audition_notes_off_a_key_in_the_pattern_editor_sounds_nothing() {
    let mut reader = on_recording_roll(MSG_CURSOR_RECORDING);
    reader.click_placed_button(Command::AuditionNotes);
    reader.take_midi_key(pressed(C));
    assert!(reader.sounding_keys().is_empty());
    reader.take_midi_key(released(C));
    assert_eq!(notes_from(&reader, FIRST), lasting(&[C], ENTRY_STEPS));
}

/// On a kit pattern a key sounds nothing.
#[test]
fn a_key_on_a_kit_pattern_sounds_nothing() {
    let mut reader = kit();
    reader.take_midi_key(pressed(C));
    assert!(reader.sounding_keys().is_empty());
}

/// What opens, from Arrange, the page of the tests' track and the settings of a clip of it.
static OPEN_TRACK_OR_CLIP: &[fn(&mut UiDescriptionReader)] = &[
    |reader| reader.click_track(TEST_TRACK, UiClickCount::Double),
    |reader| reader.open_clip_settings(TEST_TRACK, TEST_SCENE),
];

/// On a track's page and on the settings of a clip a key always sounds the track's instrument, Audition notes off and
/// Recording off, writing nothing; on Arrange with its cursor on the song's corner it sounds nothing (3490 B, 3491 A).
#[test]
fn a_key_on_a_tracks_or_a_clips_page_always_sounds_its_instrument_and_on_arranges_corner_nothing() {
    let mut reader = UiDescriptionReader::new();
    reader.click_cell(TEST_TRACK, TEST_SCENE, UiClickCount::Double);
    reader.click_placed_button(Command::AuditionNotes);
    let before = reader.saved_set();
    for open in OPEN_TRACK_OR_CLIP {
        reader.press(ARRANGE_KEY);
        open(&mut reader);
        let place = format!("{:?}", reader.shown_place());
        assert!(is_key_heard(&mut reader), "{place}");
    }
    reader.press(ARRANGE_KEY);
    reader.press(Key::Home);
    reader.take_midi_key(pressed(G));
    assert!(reader.sounding_keys().is_empty(), "Arrange's corner sounds nothing");
    assert_eq!(reader.saved_set(), before, "nothing is written");
}

/// On Arrange, with Recording on, a key sounds the instrument of the track whose header or clip a click put the cursor
/// on, as the track's page does, from its press until it is let go, writing nothing.
#[test]
fn a_key_on_arrange_sounds_the_instrument_of_the_track_or_clip_under_the_cursor() {
    let mut reader = UiDescriptionReader::new();
    set_recording(&mut reader, MSG_CURSOR_RECORDING);
    let before = reader.saved_set();
    for place in [reader.track_header(TEST_TRACK), reader.cell(TEST_TRACK, TEST_SCENE)] {
        reader.click_place(&place, UiClickCount::Single);
        assert!(is_key_heard(&mut reader), "{place:?}");
    }
    assert_eq!(reader.saved_set(), before, "nothing is written");
}

/// Whether a key pressed on the page shown sounds its own note while it is held, and ends once it is let go.
fn is_key_heard(reader: &mut UiDescriptionReader) -> bool {
    is_heard_as(reader, G, G)
}

/// Whether a key pressed sounds one note while it is held, the engine it went into running, and nothing once it is let
/// go.
fn is_heard_as(reader: &mut UiDescriptionReader, key: u8, note: u8) -> bool {
    reader.take_midi_key(pressed(key));
    let is_heard =
        reader.sounding_keys() == [struck(note)] && !reader.running_key_engines().is_empty();
    reader.take_midi_key(released(key));
    is_heard && reader.sounding_keys().is_empty()
}

/// The tests' track's page opened from Arrange, where a reader stands, on its Filter tab, the cursor on the
/// tab's first gauge.
pub(crate) fn on_filter_gauge(mut reader: UiDescriptionReader) -> UiDescriptionReader {
    reader.open_instrument(TEST_TRACK);
    reader.click(MSG_FILTER_TAB, UiClickCount::Single);
    let gauge = reader.details().and_then(|page| {
        let mut gauges =
            page.tab_fields().filter(|field| matches!(field.control, UiFieldControl::Gauge { .. }));
        gauges.next().map(|field| field.label.clone())
    });
    let gauge = gauge.expect("the Filter tab has a gauge");
    reader.click(&gauge, UiClickCount::Single);
    reader
}

/// `]` on the gauge under the cursor, which changes the set.
pub(crate) fn step_up(reader: &mut UiDescriptionReader) {
    let before = reader.saved_set();
    reader.press(STEP_UP_KEY);
    assert_ne!(reader.saved_set(), before, "the setting steps");
}

/// On a track's page a key sounds the track's instrument however the page was reached: opened from Arrange, after a tab
/// is chosen, after a setting is stepped, and from a kit pattern's page by the context bar, where C1 plays the kit's
/// first voice, the kick.
#[test]
fn a_key_on_a_tracks_page_sounds_however_the_page_was_reached() {
    let mut reader = UiDescriptionReader::new();
    reader.open_instrument(TEST_TRACK);
    assert!(is_key_heard(&mut reader), "opened from Arrange");
    let mut reader = on_filter_gauge(UiDescriptionReader::new());
    assert!(is_key_heard(&mut reader), "after a tab change");
    step_up(&mut reader);
    assert!(is_key_heard(&mut reader), "after an edit");
    let mut from_kit = kit();
    from_kit.click_context(PageName::TRACK);
    let kick = u8::try_from(GmDrum::KICK).expect("a MIDI note");
    assert!(is_heard_as(&mut from_kit, C1, kick), "from a kit pattern");
}

/// Open the page of its own the field with a label is edited on, by ENTER, and check that a key there sounds the
/// instrument it sounds on the page the field is on, and that its release ends it, writing nothing.
fn assert_heard_on_editor(reader: &mut UiDescriptionReader, field: &str) {
    let on_page = reader.keys_instrument();
    assert!(on_page.is_some(), "{field}: the page it is on sounds the keys");
    reader.move_to(field);
    assert!(reader.drawing().is_none(), "{field}: no steps are drawn where it is a field");
    reader.press(Key::Enter);
    assert!(reader.drawing().is_some(), "ENTER opens {field}'s page, which draws its steps");
    let before = reader.saved_set();
    assert_eq!(reader.keys_instrument(), on_page, "{field}: the same instrument");
    assert!(is_key_heard(reader), "{field}: a key sounds until it is let go");
    assert_eq!(reader.saved_set(), before, "{field}: nothing is written");
}

/// A field edited on a page of its own sounds the keys there as the page it is on does: SID's Arpeggio on a track's
/// page, and an Arpeggiator's Offsets and a Timing's Rush steps on a track's and on a clip's.
#[test]
fn a_key_on_a_settings_own_page_sounds_the_instrument_of_the_track_or_clip_it_was_opened_from() {
    assert_heard_on_editor(&mut on_arpeggio_field(), MSG_ARPEGGIO_LABEL);
    let tabs = [
        (arp::MSG_TAB_LABEL, arp::MSG_OFFSETS_LABEL),
        (timing::MSG_TAB_LABEL, timing::MSG_RUSH_STEPS_LABEL),
    ];
    for open in OPEN_TRACK_OR_CLIP {
        for (tab, field) in tabs {
            let mut reader = UiDescriptionReader::new();
            open(&mut reader);
            reader.click(tab, UiClickCount::Single);
            reader.turn_on_switches();
            assert_heard_on_editor(&mut reader, field);
        }
    }
}

/// A key held on a track's page hears a setting stepped while it sounds: the window's next tick gives the song's
/// engine, which the key sounds in, the sound as edited, the key still held, and the next key is sent the same.
#[test]
fn a_key_held_hears_a_setting_stepped_while_it_sounds() {
    let mut reader = on_filter_gauge(UiDescriptionReader::new());
    reader.take_midi_key(pressed(G));
    let before = reader.sent_keys_sound();
    assert!(before.is_some(), "the key's sound is sent");
    step_up(&mut reader);
    reader.tick();
    let edited = reader.sent_keys_sound();
    assert_ne!(edited, before, "the edited sound is sent");
    assert_eq!(reader.sounding_keys(), [struck(G)], "the key is still held");
    play(&mut reader, &[G]);
    assert_eq!(reader.sent_keys_sound(), edited, "the next key's sound");
}

/// Whether a key pressed on the page the reader shows went into the song's engine, the one that plays the track's
/// instrument, as a note on its route at the velocity it sounds; let go after.
fn is_sent_into_songs_engine(reader: &mut UiDescriptionReader) -> bool {
    let before = reader.keys_sent_to_song(G);
    reader.take_midi_key(pressed(G));
    let is_in_song = reader.running_key_engines() == [KeyEngine::Song]
        && reader.keys_sent_to_song(G) == before + 1;
    reader.take_midi_key(released(G));
    is_in_song
}

/// A key on a track's page goes into the song's engine, which plays the track's one instrument, while the
/// song does not play and while it plays, with no instrument of its own (3962 A).
#[test]
fn a_key_on_a_track_goes_into_the_songs_engine_stopped_and_playing() {
    let mut reader = UiDescriptionReader::new();
    reader.open_instrument(TEST_TRACK);
    assert!(is_sent_into_songs_engine(&mut reader), "while the song does not play");
    reader.play_song();
    reader.open_instrument(TEST_TRACK);
    assert!(is_sent_into_songs_engine(&mut reader), "while the song plays");
    assert!(reader.is_song_playing(), "the song goes on");
}

/// The key that asks a Speech instrument's Preview words; the type of oscillators that says words, and its field that
/// has each note say a word; and the lines typed into the Preview words.
const PREVIEW_WORDS_KEY: Key = Key::Character('p');
const SPEECH: &str = "Speech";
const NOTE_TRIGGER_FIELD: &str = "Note trigger";
pub(super) const TYPED_WORDS: &str = "hello there\ngoodbye";
const OTHER_WORDS: &str = "one two";

/// A track's page on its Oscillators tab, its Type set to Speech.
pub(super) fn on_speech() -> UiDescriptionReader {
    let mut reader = UiDescriptionReader::new();
    reader.open_instrument(TEST_TRACK);
    reader.click(MSG_OSCILLATORS_TAB, UiClickCount::Single);
    choose_speech(&mut reader);
    reader
}

/// Speech chosen in the Type of the tab shown.
fn choose_speech(reader: &mut UiDescriptionReader) {
    reader.click(MSG_PART_TYPE_LABEL, UiClickCount::Single);
    reader.click_subwindow_row(SPEECH);
}

/// Words typed into the instrument's Preview words.
pub(super) fn type_preview_words(reader: &mut UiDescriptionReader, words: &str) {
    reader.press(PREVIEW_WORDS_KEY);
    reader.type_in_box(words);
    reader.press(Key::Enter);
}

/// What each of some keys says, pressed and let go one after another, each sounding at its own pitch.
fn said_by_keys(reader: &mut UiDescriptionReader, keys: &[u8]) -> Vec<String> {
    let mut said = Vec::new();
    for key in keys {
        reader.take_midi_key(pressed(*key));
        assert_eq!(reader.sounding_keys(), [struck(*key)], "key {key} sounds at its pitch");
        said.extend(reader.said_words());
        reader.take_midi_key(released(*key));
    }
    said
}

/// A key on a Speech instrument whose Preview words are typed says the first line from the beginning at the key's
/// pitch, the next key saying it from the beginning again (3892 A).
#[test]
fn each_key_on_a_speech_instrument_says_its_preview_words_from_the_beginning() {
    let mut reader = on_speech();
    type_preview_words(&mut reader, TYPED_WORDS);
    let beginning = TYPED_WORDS.lines().next().expect("a first line");
    assert_eq!(said_by_keys(&mut reader, &[C, G]), [beginning, beginning]);
}

/// A key on a Speech instrument without words of its own says those every one is tried with, and nothing of them is
/// written into the set.
#[test]
fn a_key_on_a_speech_instrument_without_words_says_the_words_it_is_tried_with() {
    let mut reader = on_speech();
    let before = reader.saved_set();
    assert_eq!(said_by_keys(&mut reader, &[C, G]), [MSG_PREVIEW_WORDS, MSG_PREVIEW_WORDS]);
    assert_eq!(reader.saved_set(), before, "nothing is written");
}

/// With Note trigger on, each key says the next word at its own pitch, through every line and then from the first word
/// again; and from the first word once Stop is pressed, other words are typed, Note trigger is turned off and on, or
/// another instrument is played.
#[test]
fn with_note_trigger_on_each_key_says_the_next_word_and_starts_over() {
    let mut reader = on_speech();
    reader.move_to(NOTE_TRIGGER_FIELD);
    reader.press(Key::Space);
    let tried: Vec<&str> = MSG_PREVIEW_WORDS.split_whitespace().collect();
    let keys = [C, D, E, G];
    assert_eq!(said_by_keys(&mut reader, &keys), tried);
    assert_eq!(said_by_keys(&mut reader, &keys), tried, "after the last, the first");

    type_preview_words(&mut reader, TYPED_WORDS);
    let typed: Vec<&str> = TYPED_WORDS.split_whitespace().collect();
    let [hello, there, goodbye] = typed[..] else { panic!("three words") };
    let others: Vec<&str> = OTHER_WORDS.split_whitespace().collect();
    assert_eq!(said_by_keys(&mut reader, &keys), [hello, there, goodbye, hello], "other words");
    reader.click_titled(KeyRegion::TopBar, ActionTitle::STOP);
    assert_eq!(said_by_keys(&mut reader, &[C, D]), [hello, there], "after Stop");
    type_preview_words(&mut reader, OTHER_WORDS);
    assert_eq!(said_by_keys(&mut reader, &[C]), others[..1], "words typed again");
    reader.move_to(NOTE_TRIGGER_FIELD);
    reader.press(Key::Space);
    let whole = said_by_keys(&mut reader, &[C, D]);
    assert_eq!(whole, [OTHER_WORDS, OTHER_WORDS], "Note trigger off");
    reader.press(Key::Space);
    assert_eq!(said_by_keys(&mut reader, &[C]), others[..1], "and on again");
    reader.press(ARRANGE_KEY);
    reader.open_instrument(MATRIX_TRACK);
    assert!(said_by_keys(&mut reader, &[C]).is_empty(), "it says no words");
    reader.press(ARRANGE_KEY);
    reader.open_instrument(TEST_TRACK);
    assert_eq!(said_by_keys(&mut reader, &[C, D]), others, "another played between");
}

/// A key on a track's page whose keys' sender has stopped, as a failing backend stops it, starts the sender again
/// and sounds, where it sounded nothing until another track's instrument was played.
#[test]
fn a_key_after_the_keys_sender_stopped_starts_it_again_and_sounds() {
    let mut reader = UiDescriptionReader::new();
    reader.click_track(TEST_TRACK, UiClickCount::Double);
    reader.take_midi_key(pressed(G));
    assert_eq!(reader.running_key_engines(), [KeyEngine::Song]);
    reader.stop_songs_engine();
    assert_eq!(reader.running_key_engines(), [], "it has stopped");
    reader.take_midi_key(released(G));
    assert!(is_key_heard(&mut reader), "after the sender stopped");
}

/// Continuous step recording on the pattern's last step adds a step after it and moves onto it.
#[test]
fn continuous_step_recording_on_the_last_step_adds_a_step_and_moves_onto_it() {
    let mut reader = roll_of(&[]);
    set_recording(&mut reader, MSG_CONTINUOUS_STEP_RECORDING);
    let steps = step_count(&reader);
    reader.press(Key::End);
    let last = cursor_step(&reader);
    play(&mut reader, &[C]);
    assert_eq!(step_count(&reader), steps + 1);
    assert_eq!(cursor_step(&reader), last + 1);
}

/// The set of two drum voice tracks, a built-in kit's track and a melodic one; the kit's track and its beat, and the
/// track and beat of the drum whose hit rings out on its own.
const DRUM_VOICES: &str = "pages/drum_voices.yml";
const KIT_TRACK: &str = "drum kit";
const KIT_BEAT: &str = "kit beat";
const HIT_DRUM_TRACK: &str = "hit drum";
const HIT_BEAT: &str = "hit beat";
/// A step of the hit beat with no note.
const EMPTY_HIT_STEP: usize = 3;
/// C1, the key of a kit's first voice, where General MIDI puts the bass drum, and the keys of an octave.
const C1: u8 = 36;
const OCTAVE: u8 = 12;

fn drum_voices() -> Document {
    Document::new(read_set(DRUM_VOICES), None)
}

/// The drum voices set, on the page of a track of a name.
fn on_track_page(name: &str) -> UiDescriptionReader {
    let mut reader = UiDescriptionReader::of(window_on(drum_voices()));
    reader.click_track(name, UiClickCount::Double);
    reader
}

/// On a built-in kit's track of twelve voices, a key plays the voice of its place in its octave, whatever the octave
/// (3932 A): every C the first, the kick, every C# the second, and so on, each voice as the kit's grid lists it, a
/// voice starting on its sound's note; a key let go ends its voice.
#[test]
fn any_octaves_keys_play_a_kits_twelve_voices_in_order() {
    let mut reader = on_track_page(KIT_TRACK);
    let document = drum_voices();
    let track = track_named(document.song(), KIT_TRACK);
    let voices = kit_rows(document.scope(), KIT_BEAT, track);
    assert_eq!(voices.len(), OCTAVE as usize, "the kit has twelve voices");
    for (place, voice) in voices.iter().enumerate() {
        let voice = u8::try_from(voice.sound).expect("a MIDI note");
        let in_c1 = C1 + place as u8;
        for key in [in_c1 - OCTAVE, in_c1, in_c1 + 2 * OCTAVE] {
            assert!(is_heard_as(&mut reader, key, voice), "the key {key} plays voice {place}");
        }
    }
}

/// The track of a built-in kit of thirteen voices, the note its thirteenth voice answers to, and its first, second and
/// twelfth voices' notes, as the drum voices set lists them.
const BIG_KIT_TRACK: &str = "big kit";
const THIRTEENTH_VOICE: u8 = 75;
const FIRST_VOICE: u8 = 36;
const SECOND_VOICE: u8 = 35;
const TWELFTH_VOICE: u8 = 56;

/// On a built-in kit of more than twelve voices, the keys counted up from C1 play the voices past the twelfth, C2 the
/// thirteenth (3932 A); every other key plays the voice of its place in its octave, C# above C2 the second, since the
/// kit has no fourteenth, and C3 the first.
#[test]
fn the_keys_from_c1_up_play_a_kits_voices_past_the_twelfth() {
    let mut reader = on_track_page(BIG_KIT_TRACK);
    let c2 = C1 + OCTAVE;
    assert!(is_heard_as(&mut reader, c2, THIRTEENTH_VOICE), "C2 plays the thirteenth voice");
    assert!(is_heard_as(&mut reader, c2 + 1, SECOND_VOICE), "C#2 plays the second voice");
    assert!(is_heard_as(&mut reader, c2 + OCTAVE, FIRST_VOICE), "C3 plays the first voice");
    assert!(is_heard_as(&mut reader, C1 - 1, TWELFTH_VOICE), "B0 plays the twelfth voice");
}

/// On a drum voice track, a key plays the drum in the set's drum octave whatever its own, the note the pattern's C
/// plays it at for any C (3931 A): C1, C3 and the C below C1 each play MIDI note 36, and C# two octaves up the half
/// step above it.
#[test]
fn any_octaves_key_plays_a_drum_voice_in_the_drums_own_octave() {
    let mut reader = on_track_page(HIT_DRUM_TRACK);
    for key in [C1 - OCTAVE, C1, C1 + 2 * OCTAVE] {
        assert!(is_heard_as(&mut reader, key, C1), "the key {key} plays the drum's C");
    }
    let c_sharp = C1 + 2 * OCTAVE + 1;
    assert!(is_heard_as(&mut reader, c_sharp, C1 + 1), "C# plays the drum's C#");
}

/// On a melodic track, each key plays its own note, in every octave.
#[test]
fn a_key_on_a_melodic_track_plays_its_own_note() {
    let mut reader = on_track_page(LEAD);
    for key in [C1, C, C + 2 * OCTAVE] {
        assert!(is_heard_as(&mut reader, key, key), "the key {key} plays itself");
    }
}

/// A key recorded into a drum voice's pattern is written in the set's drum octave, whatever the key's own,
/// so that the step plays the note the key sounded (3931 A): C two octaves above C1 writes C in the drum octave, which
/// the pattern plays as MIDI note 36, on the row of the hit that the beat has.
#[test]
fn a_key_recorded_into_a_drum_voice_pattern_is_written_in_the_drums_own_octave() {
    let mut reader = UiDescriptionReader::of(window_on(drum_voices()));
    set_recording(&mut reader, MSG_CURSOR_RECORDING);
    reader.open_pattern(HIT_BEAT);
    reader.move_to_step(EMPTY_HIT_STEP);
    assert_eq!(notes_from(&reader, EMPTY_HIT_STEP), [], "the step with no note");
    play(&mut reader, &[C1 + 2 * OCTAVE]);
    assert_eq!(notes_from(&reader, EMPTY_HIT_STEP), lasting(&[C1], 1));
}
