// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A MIDI keyboard's keys, fed as the messages a keyboard sends, no device needed: in the pattern editor each Recording
//! mode on the rows view and the piano roll, keys held together, a kit pattern, and Recording off; the keys held
//! sounding there with Audition notes on, and always on a track's and a clip's page; and a note written by a key of the
//! computer heard once.

use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::kind::ValueKind;
use llamatron_core::editing::setting::Setting;
use llamatron_document::testing::fixtures::wizard_song;
use llamatron_document::testing::found::track_named;
use llamatron_document::testing::sets::read_set;
use llamatron_document::testing::test_names::LEAD;
use llamatron_document::Document;
use llamatron_midi::drums::GmDrum;
use llamatron_midi::{NOTE_OFF, NOTE_ON};
use llamatron_model::commands::operation::{Request, Target};
use llamatron_model::file::constants::file_format::{PatternRowWords, SetSectionWords};
use llamatron_model::objects::clip;
use llamatron_model::objects::generators::{arp, timing};
use llamatron_model::objects::global::midi_input::{
    MidiRecording, AUDITION_NOTES, AUDITION_VELOCITY, CHORDS_ENABLED, MIDI_INPUT_CHANNEL,
    MIDI_RECORDING,
};
use llamatron_model::objects::ids::{ClipId, SceneId, TrackId};
use llamatron_model::objects::instrument::listened_instrument::ListenInstrument;
use llamatron_model::objects::instrument::owner::InstrumentOwner;
use llamatron_model::objects::instrument::sound::Sound;
use llamatron_model::objects::pattern::kit_rows::kit_rows;
use llamatron_model::objects::pattern::notes::{played_scale, value};
use llamatron_model::objects::pattern::played_keys::{PlayedKeys, PlayedSpan, WRITE_PLAYED_KEYS};
use llamatron_model::objects::pattern::roll::Roll;
use llamatron_model::objects::scale::new_scale::ADD_SCALE;
use llamatron_model::objects::scene::Scene;
use llamatron_model::objects::setlist::{Setlist, DEFAULT_DRUM_OCTAVE};
use llamatron_model::objects::track::MUTE;
use llamatron_model::pages::track_half::TrackHalf;
use llamatron_playback::realtime::keyboard::KeyMessage;
use llamatron_playback::realtime::keys::{KeyEngine, Keys, SoundingKey};
use llamatron_playback::realtime::test_clock::TestClock;
use llamatron_playback::realtime::timeline::TimelineEvent;
use llamatron_strings::messages::MSG_CHORD_NOT_RECOGNIZED;
use llamatron_strings::synths::{
    MSG_ARPEGGIO_LABEL, MSG_FILTER_TAB, MSG_OSCILLATORS_TAB, MSG_PART_TYPE_LABEL, MSG_PREVIEW_WORDS,
};

use super::arpeggio_editor_tests::on_arpeggio_field;
use super::kit_keys_tests::{on_kit, INSTRUMENT_KEY};
use super::offsets_editor_tests::on_offsets;
use super::pattern_edits_tests::{
    down_into_drawing, melodic_pattern, on_pattern, operated, press, set,
};
use super::roll_keys_tests::{on_roll, AUDITION_OFF, AUDITION_ON};
use super::*;
use crate::description::details::UiFieldControl;
use crate::looks::bespoke::pattern::shown_pattern;
use crate::testing::constants::{MATRIX_TRACK, TEST_TRACK};
use crate::testing::UiDescriptionReader;
use crate::window::input::UiClickCount;
use crate::window::tests::choose;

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
/// The channel the keyboard sends on, counted from 0, and another the set may hear alone, counted from 1.
const SENT_CHANNEL: u8 = 0;
const OTHER_CHANNEL: i64 = 2;
/// Chords enabled, as the Set page's toggle turns them on.
const CHORDS_ON: bool = true;

/// A key pressed, as a keyboard sends it.
pub(crate) fn pressed(note: u8) -> KeyMessage {
    KeyMessage::from_bytes(&[NOTE_ON | SENT_CHANNEL, note, VELOCITY]).expect("a note on")
}

/// A key let go, as a keyboard sends it.
pub(crate) fn released(note: u8) -> KeyMessage {
    KeyMessage::from_bytes(&[NOTE_OFF | SENT_CHANNEL, note, 0]).expect("a note off")
}

/// Keys pressed together and let go, the first pressed let go first.
fn play(window: &mut UiWindow, notes: &[u8]) {
    for note in notes {
        window.take_key(pressed(*note));
    }
    for note in notes {
        window.take_key(released(*note));
    }
}

/// A global setting changed as a person's edit on the Global tab changes it.
fn set_global<K: ValueKind>(window: &mut UiWindow, setting: &'static Setting<K>, value: K::Value) {
    let edited = window.session.edit(|scope, _| Ok(scope.global.set(setting, Some(value))?));
    edited.expect("a value it takes");
}

/// The window on a melodic pattern's rows view, with the global Recording given; what plays runs on a test's clock
/// that stands still, so that a note heard once sounds until Stop.
fn on_rows(recording: MidiRecording) -> (UiWindow, String) {
    let name = melodic_pattern(&wizard_song());
    let mut window = on_pattern(&name);
    window.session.playback.use_test_clock(&TestClock::default());
    down_into_drawing(&mut window, tabs::GRID);
    set_global(&mut window, &MIDI_RECORDING, recording);
    (window, name)
}

/// The pattern's page shown: its cursor's step, and the scale and opened track a played key is written through.
fn cursor_step(window: &UiWindow) -> usize {
    let document = &window.session.document;
    let shown = shown_pattern(document, window.session.navigation.trail().top()).expect("a page");
    shown.page(document).cursor_step()
}

/// What the model's operation writes for keys at a step, run on a copy of the window's set.
fn written(
    window: &UiWindow,
    name: &str,
    (step, keys): (usize, &[u8]),
    span: PlayedSpan,
) -> Setlist {
    let document = &window.session.document;
    let scale = played_scale(document.setlist(), document.song(), name, None);
    let keys = keys.iter().map(|key| i64::from(*key)).collect();
    let played = PlayedKeys { name: name.to_string(), step, keys, scale, span, grows: false };
    operated(window, &WRITE_PLAYED_KEYS, Target::Played(played))
}

/// Step-Recording on the rows view: a key writes the step's note through the pattern's scale once it is let go, as
/// one undo step, and the cursor moves to the next step.
#[test]
fn step_recording_writes_a_key_on_the_rows_view_and_moves_to_the_next_step() {
    let (mut window, name) = on_rows(MidiRecording::StepRecording);
    let step = cursor_step(&window);
    let before = set(&window);
    let expected = written(&window, &name, (step, &[C]), PlayedSpan::Step);
    window.take_key(pressed(C));
    assert_eq!(set(&window), before, "nothing is written while the key is held");
    window.take_key(released(C));
    assert_eq!(set(&window), expected);
    assert_ne!(set(&window), before);
    assert_eq!(cursor_step(&window), step + 1);
    window.session.document.undo();
    assert_eq!(set(&window), before, "one undo step takes the key back");
}

/// Cursor writes at the cursor and leaves it there.
#[test]
fn cursor_recording_writes_without_moving() {
    let (mut window, name) = on_rows(MidiRecording::Cursor);
    let step = cursor_step(&window);
    let expected = written(&window, &name, (step, &[E]), PlayedSpan::Step);
    play(&mut window, &[E]);
    assert_eq!(set(&window), expected);
    assert_eq!(cursor_step(&window), step);
}

/// Recording off, a key writes nothing.
#[test]
fn recording_off_writes_nothing() {
    let (mut window, _) = on_rows(MidiRecording::Off);
    let before = set(&window);
    play(&mut window, &[C]);
    assert_eq!(set(&window), before);
}

/// A key on a channel the set does not hear writes nothing.
#[test]
fn a_key_on_another_channel_writes_nothing() {
    let (mut window, _) = on_rows(MidiRecording::Cursor);
    set_global(&mut window, &MIDI_INPUT_CHANNEL, OTHER_CHANNEL);
    let before = set(&window);
    play(&mut window, &[C]);
    assert_eq!(set(&window), before);
}

/// With Chords enabled, C, E and G held together are written as their chord once all are let go; off, as the first
/// key pressed alone (3497 A).
#[test]
fn keys_held_together_are_written_as_a_chord_only_with_chords_enabled() {
    let (mut window, name) = on_rows(MidiRecording::Cursor);
    let step = cursor_step(&window);
    let first_alone = written(&window, &name, (step, &[E]), PlayedSpan::Step);
    play(&mut window, &[E, C, G]);
    assert_eq!(set(&window), first_alone);
    set_global(&mut window, &CHORDS_ENABLED, CHORDS_ON);
    let chord = written(&window, &name, (step, &[E, C, G]), PlayedSpan::Step);
    play(&mut window, &[E, C, G]);
    assert_eq!(set(&window), chord);
}

/// Keys the Chord row names no chord for are written as the lowest key, the status line saying so.
#[test]
fn a_chord_not_recognized_is_written_as_its_lowest_key() {
    let (mut window, name) = on_rows(MidiRecording::Cursor);
    set_global(&mut window, &CHORDS_ENABLED, CHORDS_ON);
    let step = cursor_step(&window);
    let expected = written(&window, &name, (step, &[C, D, E]), PlayedSpan::Step);
    play(&mut window, &[C, D, E]);
    assert_eq!(set(&window), expected);
    assert_eq!(window.session.status().text, MSG_CHORD_NOT_RECOGNIZED);
}

/// Step-Recording on the piano roll writes a note of the Entry size at the cursor and moves past it.
#[test]
fn step_recording_on_the_roll_writes_a_note_of_the_entry_size_and_moves_past_it() {
    let mut window = on_roll();
    set_global(&mut window, &MIDI_RECORDING, MidiRecording::StepRecording);
    let document = &window.session.document;
    let shown = shown_pattern(document, window.session.navigation.trail().top()).expect("a page");
    let step = cursor_step(&window);
    let expected = written(&window, &shown.name, (step, &[G]), PlayedSpan::Entry);
    play(&mut window, &[G]);
    assert_eq!(set(&window), expected);
    assert!(cursor_step(&window) > step);
}

/// The rows of the piano roll on screen, by their notes' names.
fn rows_on_screen(reader: &UiDescriptionReader) -> Vec<String> {
    let grid =
        reader.details().and_then(|details| details.grid.clone()).expect("the Roll's drawing");
    let names = grid.drawing.lines.iter().filter_map(|line| line.split_whitespace().next());
    names.map(str::to_string).collect()
}

/// A key played on the piano roll whose row is off screen scrolls the roll until that row is on it, with Recording off
/// and with it on, the cursor staying on its row; a key whose row is on screen scrolls nothing.
#[test]
fn a_key_played_on_the_roll_scrolls_it_until_the_keys_row_is_on_screen() {
    for recording in [MidiRecording::Off, MidiRecording::Cursor, MidiRecording::StepRecording] {
        let mut window = on_roll();
        set_global(&mut window, &MIDI_RECORDING, recording);
        let row =
            |window: &UiWindow| window.session.navigation.trail().top().pattern.cursor().pitch;
        let mut reader = UiDescriptionReader::of(window);
        let (before, cursor) = (rows_on_screen(&reader), row(reader.window()));
        for (note, name) in [(HIGHEST_B, HIGHEST_B_ROW), (LOWEST_B, LOWEST_B_ROW)] {
            assert!(!before.iter().any(|row| row == name), "{name} is off screen: {before:?}");
            reader.take_midi_key(pressed(note));
            let shown = rows_on_screen(&reader);
            assert!(shown.iter().any(|row| row == name), "{name} is shown once played: {shown:?}");
            reader.take_midi_key(released(note));
            let after = rows_on_screen(&reader);
            assert!(after.iter().any(|row| row == name), "{name} is still shown: {after:?}");
            assert_eq!(row(reader.window()), cursor, "the cursor stays on its row");
            reader.take_midi_key(pressed(note));
            reader.take_midi_key(released(note));
            assert_eq!(rows_on_screen(&reader), after, "a row on screen scrolls nothing");
        }
    }
}

/// On a kit pattern a key writes nothing.
#[test]
fn a_key_on_a_kit_pattern_writes_nothing() {
    let mut window = on_kit();
    set_global(&mut window, &MIDI_RECORDING, MidiRecording::Cursor);
    let before = set(&window);
    play(&mut window, &[C]);
    assert_eq!(set(&window), before);
}

/// The clips of the window's song that play a pattern, in Arrange's order.
fn clips_playing(window: &UiWindow, name: &str) -> Vec<ClipId> {
    let song = window.session.document.song();
    let plays = |scene: &Scene| {
        let clips = scene.clip_slots().iter().filter(|(_, clip)| clip.plays_pattern(name));
        clips.map(|(track, _)| ClipId { scene: scene.id(), track: *track }).collect::<Vec<_>>()
    };
    song.scenes().iter().flat_map(plays).collect()
}

/// The window on a melodic pattern that a later clip plays in a scale of the clip's own, other than the first clip's,
/// a new scale added on the Scales list for it, with Cursor recording: the window, the pattern and that later clip.
fn played_in_two_scales() -> (UiWindow, String, ClipId) {
    let (mut window, name) = on_rows(MidiRecording::Cursor);
    let clips = clips_playing(&window, &name);
    assert!(clips.len() > 1, "two clips play the pattern");
    let later = clips[clips.len() - 1];
    let added = window.session.run(&ADD_SCALE, Request::new(Target::Song));
    assert!(added.is_some(), "a scale is added");
    let song = window.session.document.current_song_name().to_string();
    let first_scale = |window: &UiWindow| {
        let document = &window.session.document;
        played_scale(document.setlist(), document.song(), &name, None)
    };
    let scales = window.session.document.setlist().names_of(SetSectionWords::SCALES);
    for scale in scales {
        window.session.document.change_set(|set| {
            let song = set.song_mut(&song).expect("the current song");
            let at = song.scene_index(later.scene).expect("the clip's scene");
            let scene = song.scene_mut(at).expect("the clip's scene");
            let clip = scene.clip_slot_mut(later.track).expect("the clip");
            clip.set(&clip::SCALE, Some(scale)).expect("a scale of the set");
        });
        let document = &window.session.document;
        let in_later = played_scale(document.setlist(), document.song(), &name, Some(later));
        if in_later != first_scale(&window) {
            return (window, name, later);
        }
    }
    panic!("the set has a scale other than the first clip's");
}

/// What the model's operation writes for a key at the cursor's step through the scale of a clip, or of none.
fn written_through(window: &UiWindow, name: &str, key: u8, opened: Option<ClipId>) -> Setlist {
    let document = &window.session.document;
    let scale = played_scale(document.setlist(), document.song(), name, opened);
    let (step, keys) = (cursor_step(window), vec![i64::from(key)]);
    let played = PlayedKeys {
        name: name.to_string(),
        step,
        keys,
        scale,
        span: PlayedSpan::Step,
        grows: false,
    };
    operated(window, &WRITE_PLAYED_KEYS, Target::Played(played))
}

/// A pattern's editor opened from a clip, by J on its cell on Arrange, writes a key in that clip's scale, not the
/// first clip's (3482 A).
#[test]
fn a_key_is_written_in_the_scale_of_the_clip_the_editor_was_opened_from() {
    let (mut window, name, later) = played_in_two_scales();
    window.show_arrange();
    window.session.navigation.trail_mut().top_mut().cursor =
        Some(Focus::Clip { track: later.track, scene: later.scene });
    window.jump();
    assert_eq!(*window.page_address(), PageAddress::pattern(&name), "J opens the pattern");
    down_into_drawing(&mut window, tabs::GRID);
    let expected = written_through(&window, &name, C, Some(later));
    assert_ne!(expected, written_through(&window, &name, C, None), "the two scales differ");
    play(&mut window, &[C]);
    assert_eq!(set(&window), expected);
}

/// A pattern's editor opened from the sidebar writes a key in the scale of the first clip playing the pattern in
/// Arrange's order.
#[test]
fn a_key_is_written_in_the_first_clips_scale_where_the_editor_was_opened_from_the_sidebar() {
    let (mut window, name, _) = played_in_two_scales();
    let expected = written_through(&window, &name, C, None);
    play(&mut window, &[C]);
    assert_eq!(set(&window), expected);
}

/// The keys sounding now, each by its note and how hard it was struck.
fn sounding(window: &UiWindow) -> Vec<SoundingKey> {
    window.session.playback.keys().sounding()
}

/// A key as it sounds, struck at the tests' velocity.
fn struck(note: u8) -> SoundingKey {
    SoundingKey { note, velocity: VELOCITY }
}

/// A key struck softly sounds at Audition velocity, which the global settings start at, whatever it was struck at
/// (3556 A).
#[test]
fn a_key_held_sounds_at_audition_velocity_where_it_is_set() {
    let (mut window, _) = on_rows(MidiRecording::Off);
    let softly = 30;
    let audition_velocity = 100;
    assert_eq!(window.session.document.global().own(&AUDITION_VELOCITY), Some(audition_velocity));
    window
        .take_key(KeyMessage::from_bytes(&[NOTE_ON | SENT_CHANNEL, C, softly]).expect("a note on"));
    let sounded = u8::try_from(audition_velocity).expect("a velocity");
    assert_eq!(sounding(&window), [SoundingKey { note: C, velocity: sounded }]);
}

/// In the pattern editor, with Recording off and Audition velocity cleared, a key held sounds from its press, as hard
/// as it was struck, until it is let go, writing nothing (MIDI-1.10, 1.16).
#[test]
fn a_key_held_in_the_pattern_editor_sounds_until_it_is_let_go_at_its_velocity() {
    let (mut window, _) = on_rows(MidiRecording::Off);
    let cleared = window.session.edit(|scope, _| Ok(scope.global.set(&AUDITION_VELOCITY, None)?));
    cleared.expect("Audition velocity cleared");
    let before = set(&window);
    let softly = 30;
    window
        .take_key(KeyMessage::from_bytes(&[NOTE_ON | SENT_CHANNEL, C, softly]).expect("a note on"));
    assert_eq!(sounding(&window), [SoundingKey { note: C, velocity: softly }]);
    window.take_key(released(C));
    assert!(sounding(&window).is_empty(), "the key let go ends");
    assert_eq!(set(&window), before, "nothing is written");
}

/// With Chords enabled off, every key held still sounds, whatever they make, though only the first is written
/// (MIDI-1.11, 1.13).
#[test]
fn every_key_held_sounds_whatever_they_make() {
    let (mut window, _) = on_rows(MidiRecording::Cursor);
    for note in [C, D, E] {
        window.take_key(pressed(note));
    }
    assert_eq!(sounding(&window), [struck(C), struck(D), struck(E)]);
    window.take_key(released(D));
    assert_eq!(sounding(&window), [struck(C), struck(E)], "only the key let go ends");
}

/// With the global Audition notes off, a key held in the pattern editor sounds nothing, though it is still written
/// (MIDI-1.15).
#[test]
fn with_audition_notes_off_a_key_in_the_pattern_editor_sounds_nothing() {
    let (mut window, name) = on_rows(MidiRecording::Cursor);
    set_global(&mut window, &AUDITION_NOTES, AUDITION_OFF);
    let step = cursor_step(&window);
    let expected = written(&window, &name, (step, &[C]), PlayedSpan::Step);
    window.take_key(pressed(C));
    assert!(sounding(&window).is_empty());
    window.take_key(released(C));
    assert_eq!(set(&window), expected);
}

/// On a kit pattern a key sounds nothing.
#[test]
fn a_key_on_a_kit_pattern_sounds_nothing() {
    let mut window = on_kit();
    window.take_key(pressed(C));
    assert!(sounding(&window).is_empty());
}

/// A track of the window's song that plays a clip and is not muted, so that a key on it sounds (4057), and the scene
/// of that clip.
fn track_with_clip(window: &UiWindow) -> (TrackId, SceneId) {
    let song = window.session.document.song();
    let is_heard = |track: &TrackId| song.track(*track).is_some_and(|held| !held.get(&MUTE));
    let found = song.scenes().iter().find_map(|scene| {
        let track = scene.clip_slots().iter().map(|(track, _)| *track).find(is_heard)?;
        Some((track, scene.id()))
    });
    found.expect("the song has a clip on a track that is not muted")
}

/// On a track's page and on a clip's page a key always sounds the track's instrument, Audition notes off and
/// Recording off, writing nothing; on Arrange with its cursor on the song's corner it sounds nothing (3490 B, 3491 A).
#[test]
fn a_key_on_a_tracks_or_a_clips_page_always_sounds_its_instrument_and_on_arranges_corner_nothing() {
    let (mut window, _) = on_rows(MidiRecording::Off);
    set_global(&mut window, &AUDITION_NOTES, AUDITION_OFF);
    let (track, scene) = track_with_clip(&window);
    let before = set(&window);
    for page in
        [PageAddress::Track { track, half: TrackHalf::Track }, PageAddress::Clip { track, scene }]
    {
        window.show_arrange();
        assert!(window.open(page.clone()), "{page:?} opens");
        window.take_key(pressed(G));
        assert_eq!(sounding(&window), [struck(G)], "{page:?}");
        window.take_key(released(G));
        assert!(sounding(&window).is_empty(), "{page:?}: the key let go ends");
    }
    window.show_arrange();
    window.session.navigation.trail_mut().top_mut().cursor = Some(Focus::Corner);
    window.take_key(pressed(G));
    assert!(sounding(&window).is_empty(), "Arrange's corner sounds nothing");
    assert_eq!(set(&window), before, "nothing is written");
}

/// On Arrange, with Recording on, a key sounds the instrument of the track whose header or clip a click put the cursor
/// on, as the track's page does, from its press until it is let go, writing nothing.
#[test]
fn a_key_on_arrange_sounds_the_instrument_of_the_track_or_clip_under_the_cursor() {
    let (mut window, _) = on_rows(MidiRecording::Cursor);
    window.show_arrange();
    let (track, scene) = track_with_clip(&window);
    let before = set(&window);
    let mut reader = UiDescriptionReader::of(window);
    for place in
        [Focus::TrackHeader { track, half: TrackHalf::Track }, Focus::Clip { track, scene }]
    {
        assert!(reader.click_place(&place, UiClickCount::Single), "{place:?} is clicked");
        reader.take_midi_key(pressed(G));
        assert_eq!(sounding(reader.window()), [struck(G)], "{place:?}");
        reader.take_midi_key(released(G));
        assert!(sounding(reader.window()).is_empty(), "{place:?}: the key let go ends");
    }
    assert_eq!(set(reader.window()), before, "nothing is written");
}

/// Whether a key pressed on the page the reader shows sounds through a running sender while it is held, and ends once
/// it is let go.
fn is_key_heard(reader: &mut UiDescriptionReader) -> bool {
    is_heard_as(reader, G, G)
}

/// Whether a key pressed sounds a note while it is held, the engine it went into running, and ends once it is let go.
fn is_heard_as(reader: &mut UiDescriptionReader, key: u8, note: u8) -> bool {
    reader.take_midi_key(pressed(key));
    let playback = &reader.window().session.playback;
    let engines = playback.keys().engines();
    let is_heard = sounding(reader.window()) == [struck(note)]
        && engines.iter().all(|engine| playback.is_key_engine_running(*engine));
    reader.take_midi_key(released(key));
    is_heard && sounding(reader.window()).is_empty()
}

/// The tests' track's Instrument page opened from Arrange, where a reader stands, on its Filter tab, the cursor on the
/// tab's first gauge.
pub(crate) fn on_filter_gauge(mut reader: UiDescriptionReader) -> UiDescriptionReader {
    assert!(reader.open_instrument(TEST_TRACK), "the track's Instrument page opens");
    assert!(reader.click(MSG_FILTER_TAB, UiClickCount::Single));
    let gauge = reader.details().and_then(|page| {
        let mut gauges =
            page.fields().filter(|field| matches!(field.control, UiFieldControl::Gauge { .. }));
        gauges.next().map(|field| field.label.clone())
    });
    let gauge = gauge.expect("the Filter tab has a gauge");
    assert!(reader.click(&gauge, UiClickCount::Single));
    reader
}

/// `]` on the gauge under the cursor, which changes the set.
pub(crate) fn step_up(reader: &mut UiDescriptionReader) {
    let before = set(reader.window());
    reader.press(Key::Character(']'));
    assert_ne!(set(reader.window()), before, "the setting steps");
}

/// On a track's Instrument page a key sounds the track's instrument however the page was reached: opened from
/// Arrange, after a tab is chosen, after a setting is stepped, and by `I` from a kit pattern's grid, where C1 plays
/// the kit's first voice, the kick.
#[test]
fn a_key_on_the_instrument_page_sounds_however_the_page_was_reached() {
    let mut reader = UiDescriptionReader::new();
    assert!(reader.open_instrument(TEST_TRACK), "the track's Instrument page opens");
    assert!(is_key_heard(&mut reader), "opened from Arrange");
    let mut reader = on_filter_gauge(UiDescriptionReader::new());
    assert!(is_key_heard(&mut reader), "after a tab change");
    step_up(&mut reader);
    assert!(is_key_heard(&mut reader), "after an edit");
    let mut from_kit = UiDescriptionReader::of(on_kit());
    from_kit.press(INSTRUMENT_KEY);
    assert!(
        matches!(from_kit.window().page_address(), PageAddress::Track { .. }),
        "I opens the track"
    );
    let kick = u8::try_from(GmDrum::KICK).expect("a MIDI note");
    assert!(is_heard_as(&mut from_kit, C1, kick), "by I from a kit pattern");
}

/// Open the page of its own the field with a label is edited on, by ENTER, and check that a key there sounds the
/// instrument it sounds on the page the field is on, and that its release ends it, writing nothing.
fn assert_heard_on_editor(reader: &mut UiDescriptionReader, field: &str) {
    let instrument = |reader: &UiDescriptionReader| reader.window().session.keys_instrument();
    let on_page = instrument(reader);
    assert!(on_page.is_some(), "{field}: the page it is on sounds the keys");
    open_editor(reader, field);
    let before = set(reader.window());
    assert_eq!(instrument(reader), on_page, "{field}: the same instrument");
    assert!(is_key_heard(reader), "{field}: a key sounds until it is let go");
    assert_eq!(set(reader.window()), before, "{field}: nothing is written");
}

/// ENTER on a field, which opens the page of its own it is edited on.
fn open_editor(reader: &mut UiDescriptionReader, field: &str) {
    assert!(reader.move_to(field), "the cursor reaches {field}");
    reader.press(Key::Enter);
    assert!(
        matches!(reader.window().page_address(), PageAddress::OwnEditor(_)),
        "ENTER opens {field}'s page"
    );
}

/// A field edited on a page of its own sounds the keys there as the page it is on does: SID's Arpeggio on a track's
/// Instrument page, and an Arpeggiator's Offsets and a Timing's Rush steps on a track's and on a clip's.
#[test]
fn a_key_on_a_settings_own_page_sounds_the_instrument_of_the_track_or_clip_it_was_opened_from() {
    assert_heard_on_editor(&mut on_arpeggio_field(), MSG_ARPEGGIO_LABEL);
    let (track, scene) = track_with_clip(UiDescriptionReader::new().window());
    let tabs = [
        (arp::MSG_TAB_LABEL, arp::MSG_OFFSETS_LABEL),
        (timing::MSG_TAB_LABEL, timing::MSG_RUSH_STEPS_LABEL),
    ];
    for place in
        [Focus::TrackHeader { track, half: TrackHalf::Track }, Focus::Clip { track, scene }]
    {
        for (tab, field) in tabs {
            let mut reader = UiDescriptionReader::new();
            assert!(reader.click_place(&place, UiClickCount::Double), "{place:?} opens its page");
            assert!(reader.click(tab, UiClickCount::Single), "{place:?} has the tab {tab}");
            assert_heard_on_editor(&mut reader, field);
        }
    }
}

/// The Offsets of an Arpeggiator of the sidebar's list, opened from the generator's own page, sound nothing, as that
/// page does.
#[test]
fn a_key_on_the_offsets_of_the_sidebars_arpeggiator_sounds_nothing() {
    let mut reader = on_offsets();
    reader.take_midi_key(pressed(G));
    assert!(sounding(reader.window()).is_empty());
}

/// A key held on the Instrument page hears a setting stepped while it sounds: the window's next tick gives the song's
/// engine, which the key sounds in, the sound as edited, the key still held, where before the edit was heard only from
/// the next key.
#[test]
fn a_key_held_hears_a_setting_stepped_while_it_sounds() {
    let mut reader = on_filter_gauge(UiDescriptionReader::new());
    reader.take_midi_key(pressed(G));
    let listened = reader.window().session.keys_instrument().expect("the track's instrument");
    let owner = listened.key().and_then(InstrumentOwner::of_key).expect("a track's instrument");
    let sent = |reader: &UiDescriptionReader| {
        let engine = reader.window().session.playback.key_transport(KeyEngine::Song);
        engine.sent_sound(owner.track).cloned()
    };
    let before = sent(&reader);
    assert!(before.is_some(), "the key's sound is sent");
    step_up(&mut reader);
    reader.tick();
    let edited = Keys::sound(&reader.window().session.document, &listened);
    assert_ne!(sent(&reader), before, "the edited sound is sent");
    assert_eq!(sent(&reader), edited);
    assert_eq!(sounding(reader.window()), [struck(G)], "the key is still held");
}

/// A note's start as the engine is sent it.
const SENT_NOTE_ON: i64 = NOTE_ON as i64;

/// Whether a key pressed on the page the reader shows went into the song's engine, the one that plays the track's
/// instrument, as a note on its route at the velocity it sounds; let go after.
fn is_sent_into_songs_engine(reader: &mut UiDescriptionReader) -> bool {
    let keys_sent = |reader: &UiDescriptionReader| {
        let engine = reader.window().session.playback.key_transport(KeyEngine::Song);
        let is_keys_start = |event: &&TimelineEvent| {
            event.number == i64::from(G) && event.kind == SENT_NOTE_ON && event.tag.is_keys()
        };
        engine.sent_events().iter().filter(is_keys_start).count()
    };
    let before = keys_sent(reader);
    reader.take_midi_key(pressed(G));
    let is_in_song = reader.window().session.playback.keys().engines() == [KeyEngine::Song]
        && keys_sent(reader) == before + 1;
    reader.take_midi_key(released(G));
    is_in_song
}

/// A key on a track's Instrument page goes into the song's engine, which plays the track's one instrument, while the
/// song does not play and while it plays, with no instrument of its own (3962 A).
#[test]
fn a_key_on_a_track_goes_into_the_songs_engine_stopped_and_playing() {
    let (window, _) = on_rows(MidiRecording::Off);
    let (track, _) = track_with_clip(&window);
    let track = window.session.document.song().track_name(track);
    let mut reader = UiDescriptionReader::of(window);
    reader.send(choose(Command::BackToArrange));
    assert!(reader.open_instrument(&track), "the track's Instrument page opens");
    assert!(is_sent_into_songs_engine(&mut reader), "while the song does not play");
    reader.play_song();
    assert!(reader.open_instrument(&track), "the track's Instrument page opens");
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

/// The pieces of Words the keys held say on the instrument the page shown plays them on, a line or a word each.
fn words_said(window: &UiWindow) -> Vec<String> {
    let setlist = window.session.document.setlist();
    let Some(ListenInstrument::Held(key)) = window.session.keys_instrument() else {
        return Vec::new();
    };
    let mut tried = setlist.instrument(&key).expect("the track's instrument").clone();
    tried.prepare_to_try();
    let lines = setlist.words_lines(&tried);
    let pieces = Sound::of(&tried).speech_cue().pieces(&lines);
    let said = window.session.playback.keys().said_lines();
    said.iter().map(|said| pieces[usize::from(said.line)].to_string()).collect()
}

/// A track's Instrument page on its Oscillators tab, its Type set to Speech.
pub(super) fn on_speech() -> UiDescriptionReader {
    let mut reader = UiDescriptionReader::new();
    assert!(reader.open_instrument(TEST_TRACK), "the track's Instrument page opens");
    assert!(reader.click(MSG_OSCILLATORS_TAB, UiClickCount::Single));
    choose_speech(&mut reader);
    reader
}

/// Speech chosen in the Type of the tab shown.
fn choose_speech(reader: &mut UiDescriptionReader) {
    assert!(reader.click(MSG_PART_TYPE_LABEL, UiClickCount::Single), "the Type's picker opens");
    assert!(reader.click_subwindow_row(SPEECH), "Speech is offered");
}

/// Words typed into the instrument's Preview words.
pub(super) fn type_preview_words(reader: &mut UiDescriptionReader, words: &str) {
    reader.press(PREVIEW_WORDS_KEY);
    assert!(reader.type_in_box(words), "P opens the box of the Preview words");
    reader.press(Key::Enter);
}

/// What each of some keys says, pressed and let go one after another, each sounding at its own pitch.
fn said_by_keys(reader: &mut UiDescriptionReader, keys: &[u8]) -> Vec<String> {
    let mut said = Vec::new();
    for key in keys {
        reader.take_midi_key(pressed(*key));
        assert_eq!(sounding(reader.window()), [struck(*key)], "key {key} sounds at its pitch");
        said.extend(words_said(reader.window()));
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
    let before = set(reader.window());
    assert_eq!(said_by_keys(&mut reader, &[C, G]), [MSG_PREVIEW_WORDS, MSG_PREVIEW_WORDS]);
    assert_eq!(set(reader.window()), before, "nothing is written");
}

/// With Note trigger on, each key says the next word at its own pitch, through every line and then from the first word
/// again; and from the first word once Stop is pressed, other words are typed, Note trigger is turned off and on, or
/// another instrument is played.
#[test]
fn with_note_trigger_on_each_key_says_the_next_word_and_starts_over() {
    let mut reader = on_speech();
    assert!(reader.move_to(NOTE_TRIGGER_FIELD));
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
    reader.send(choose(Command::Stop));
    assert_eq!(said_by_keys(&mut reader, &[C, D]), [hello, there], "after Stop");
    type_preview_words(&mut reader, OTHER_WORDS);
    assert_eq!(said_by_keys(&mut reader, &[C]), others[..1], "words typed again");
    assert!(reader.move_to(NOTE_TRIGGER_FIELD));
    reader.press(Key::Space);
    let whole = said_by_keys(&mut reader, &[C, D]);
    assert_eq!(whole, [OTHER_WORDS, OTHER_WORDS], "Note trigger off");
    reader.press(Key::Space);
    assert_eq!(said_by_keys(&mut reader, &[C]), others[..1], "and on again");
    reader.press(Key::Escape);
    assert!(reader.open_instrument(MATRIX_TRACK), "another track's Instrument page opens");
    assert!(said_by_keys(&mut reader, &[C]).is_empty(), "it says no words");
    reader.press(Key::Escape);
    assert!(reader.open_instrument(TEST_TRACK), "the track's Instrument page opens again");
    assert_eq!(said_by_keys(&mut reader, &[C, D]), others, "another played between");
}

/// A key on a track's page whose keys' sender has stopped, as a failing backend stops it, starts the sender again
/// and sounds, where it sounded nothing until another track's instrument was played.
#[test]
fn a_key_after_the_keys_sender_stopped_starts_it_again_and_sounds() {
    let (mut window, _) = on_rows(MidiRecording::Off);
    let (track, _) = track_with_clip(&window);
    window.show_arrange();
    assert!(
        window.open(PageAddress::Track { track, half: TrackHalf::Track }),
        "the track's page opens"
    );
    window.take_key(pressed(G));
    window.take_key(released(G));
    window.session.playback.stop_key_sender(KeyEngine::Song);
    assert!(!window.session.playback.is_key_engine_running(KeyEngine::Song), "it has stopped");
    assert!(is_key_heard(&mut UiDescriptionReader::of(window)), "after the sender stopped");
}

/// `]` on a step's Degree in the rows view writes its note, which is heard once while Audition notes is on and is
/// written silently while it is off (MIDI-1.7, 1.15).
#[test]
fn a_note_stepped_in_the_rows_view_is_heard_once_only_with_audition_notes_on() {
    let is_heard = |auditions: bool| {
        let (mut window, _) = on_rows(MidiRecording::Off);
        set_global(&mut window, &AUDITION_NOTES, auditions);
        let before = set(&window);
        press(&mut window, &[Key::Character(']')]);
        assert_ne!(set(&window), before, "the note is written");
        window.is_playing()
    };
    assert!(is_heard(AUDITION_ON), "heard with Audition notes on");
    assert!(!is_heard(AUDITION_OFF), "silent with Audition notes off");
}

/// Continuous step recording on the pattern's last step adds a step after it and moves onto it.
#[test]
fn continuous_step_recording_on_the_last_step_adds_a_step_and_moves_onto_it() {
    let (mut window, name) = on_rows(MidiRecording::ContinuousStepRecording);
    let steps = |window: &UiWindow| {
        window.session.document.setlist().pattern(&name).expect("the pattern").step_count() as usize
    };
    let last = steps(&window) - 1;
    window.session.navigation.trail_mut().top_mut().pattern.go_to_step(last);
    play(&mut window, &[C]);
    let added = last + 1;
    assert_eq!(steps(&window), added + 1);
    assert_eq!(cursor_step(&window), added);
}

/// The set of two drum voice tracks, a built-in kit's track and a melodic one; the kit's track and its beat, and the
/// track and beat of the drum whose hit rings out on its own.
const DRUM_VOICES: &str = "pages/drum_voices.yml";
const KIT_TRACK: &str = "drum kit";
const KIT_BEAT: &str = "kit beat";
const HIT_DRUM_TRACK: &str = "hit drum";
const HIT_BEAT: &str = "hit beat";
/// A step of the hit beat that holds no note.
const EMPTY_HIT_STEP: usize = 2;
/// C1, the key of a kit's first voice, where General MIDI puts the bass drum, and the keys of an octave.
const C1: u8 = 36;
const OCTAVE: u8 = 12;

/// The window on the drum voices set, on the page of a track of a name.
fn on_track_page(name: &str) -> UiWindow {
    let document = Document::new(read_set(DRUM_VOICES), None);
    let track = track_named(document.song(), name).expect("the track");
    let mut window = UiWindow::new(SetSession::new(document));
    assert!(window.open(PageAddress::Track { track, half: TrackHalf::Track }));
    window
}

/// Whether a key pressed sounds one note while it is held, and nothing once it is let go.
fn sounds_while_held(window: &mut UiWindow, key: u8, note: u8) -> bool {
    window.take_key(pressed(key));
    let is_heard = sounding(window) == [struck(note)];
    window.take_key(released(key));
    is_heard && sounding(window).is_empty()
}

/// On a built-in kit's track of twelve voices, a key plays the voice of its place in its octave, whatever the octave
/// (3932 A): every C the first, the kick, every C# the second, and so on, each voice as the kit's grid lists it, a
/// voice starting on its sound's note; a key let go ends its voice.
#[test]
fn any_octaves_keys_play_a_kits_twelve_voices_in_order() {
    let mut window = on_track_page(KIT_TRACK);
    let track = track_named(window.session.document.song(), KIT_TRACK);
    let voices: Vec<i64> = kit_rows(window.session.document.scope(), KIT_BEAT, track)
        .into_iter()
        .map(|row| row.sound)
        .collect();
    assert_eq!(voices.len(), OCTAVE as usize, "the kit has twelve voices");
    for (place, voice) in voices.iter().enumerate() {
        let voice = u8::try_from(*voice).expect("a MIDI note");
        let in_c1 = C1 + place as u8;
        for key in [in_c1 - OCTAVE, in_c1, in_c1 + 2 * OCTAVE] {
            assert!(
                sounds_while_held(&mut window, key, voice),
                "the key {key} plays voice {place}"
            );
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
    let mut window = on_track_page(BIG_KIT_TRACK);
    let c2 = C1 + OCTAVE;
    assert!(sounds_while_held(&mut window, c2, THIRTEENTH_VOICE), "C2 plays the thirteenth voice");
    assert!(sounds_while_held(&mut window, c2 + 1, SECOND_VOICE), "C#2 plays the second voice");
    assert!(sounds_while_held(&mut window, c2 + OCTAVE, FIRST_VOICE), "C3 plays the first voice");
    assert!(sounds_while_held(&mut window, C1 - 1, TWELFTH_VOICE), "B0 plays the twelfth voice");
}

/// On a drum voice track, a key plays the drum in the set's drum octave whatever its own, the note the pattern's C
/// plays it at for any C (3931 A): C1, C3 and the C below C1 each play MIDI note 36, and C# two octaves up the half
/// step above it.
#[test]
fn any_octaves_key_plays_a_drum_voice_in_the_drums_own_octave() {
    let mut window = on_track_page(HIT_DRUM_TRACK);
    let pattern_c = Roll::of(window.session.document.scope(), HIT_BEAT).pitch_of(0);
    assert_eq!(pattern_c, Some(i64::from(C1)), "the pattern's C sounds MIDI note 36");
    for key in [C1 - OCTAVE, C1, C1 + 2 * OCTAVE] {
        assert!(sounds_while_held(&mut window, key, C1), "the key {key} plays the drum's C");
    }
    let c_sharp = C1 + 2 * OCTAVE + 1;
    assert!(sounds_while_held(&mut window, c_sharp, C1 + 1), "C# plays the drum's C#");
}

/// On a melodic track, each key plays its own note, in every octave.
#[test]
fn a_key_on_a_melodic_track_plays_its_own_note() {
    let mut window = on_track_page(LEAD);
    for key in [C1, C, C + 2 * OCTAVE] {
        assert!(sounds_while_held(&mut window, key, key), "the key {key} plays itself");
    }
}

/// A key recorded into a drum voice pattern's rows view is written in the set's drum octave, whatever the key's own,
/// so that the step plays the note the key sounded (3931 A): C two octaves above C1 writes C in the drum octave, which
/// the pattern plays as MIDI note 36.
#[test]
fn a_key_recorded_into_a_drum_voice_pattern_is_written_in_the_drums_own_octave() {
    let document = Document::new(read_set(DRUM_VOICES), None);
    let mut window = UiWindow::new(SetSession::new(document));
    assert!(window.open(PageAddress::pattern(HIT_BEAT)));
    window.session.navigation.trail_mut().top_mut().pattern.go_to_step(EMPTY_HIT_STEP);
    down_into_drawing(&mut window, tabs::GRID);
    set_global(&mut window, &MIDI_RECORDING, MidiRecording::Cursor);
    let step = cursor_step(&window);
    assert_eq!(step, EMPTY_HIT_STEP, "the cursor stands on the step with no note");
    play(&mut window, &[C1 + 2 * OCTAVE]);
    let document = &window.session.document;
    let drum_octave = document.setlist().get(&DEFAULT_DRUM_OCTAVE);
    let pattern = document.setlist().pattern(HIT_BEAT).expect("the beat");
    let octave = value(pattern, PatternRowWords::OCTAVE, step).and_then(Data::as_whole);
    assert_eq!(octave, Some(i128::from(drum_octave)), "the key is written in the drum octave");
    let pitch = Roll::of(document.scope(), HIT_BEAT).pitch_of(step);
    assert_eq!(pitch, Some(i64::from(C1)), "the step plays the drum's C");
}
