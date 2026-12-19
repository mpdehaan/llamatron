// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A MIDI keyboard's keys in the pattern editor, fed as the messages a keyboard sends, no device needed: each Recording
//! mode on the rows view and the piano roll, keys held together, a kit pattern, and Recording off.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::kind::ValueKind;
use llamatron_core::editing::setting::Setting;
use llamatron_midi::{NOTE_OFF, NOTE_ON};
use llamatron_model::commands::operation::{Request, Target};
use llamatron_model::file::constants::file_format::SetSectionWords;
use llamatron_model::objects::clip;
use llamatron_model::objects::ids::ClipId;
use llamatron_model::objects::pattern::notes::played_scale;
use llamatron_model::objects::pattern::played_keys::{PlayedKeys, PlayedSpan, WRITE_PLAYED_KEYS};
use llamatron_model::objects::scale::new_scale::ADD_SCALE;
use llamatron_model::objects::scene::Scene;
use llamatron_model::objects::setlist::midi_input::{
    MidiRecording, CHORDS_ENABLED, MIDI_INPUT_CHANNEL, MIDI_RECORDING,
};
use llamatron_model::objects::setlist::Setlist;
use llamatron_playback::realtime::keyboard::KeyMessage;
use llamatron_strings::messages::MSG_CHORD_NOT_RECOGNIZED;

use super::kit_keys_tests::on_kit;
use super::pattern_edits_tests::{
    down_into_drawing, melodic_pattern, on_pattern, operated, set, wizard_song,
};
use super::roll_keys_tests::on_roll;
use super::*;
use crate::looks::bespoke::pattern::shown_pattern;

/// The keys played, by their note numbers: middle C, and the E and G above it; and how hard they are struck.
const C: u8 = 60;
const E: u8 = 64;
const G: u8 = 67;
const D: u8 = 62;
const VELOCITY: u8 = 100;
/// The channel the keyboard sends on, counted from 0, and another the set may hear alone, counted from 1.
const SENT_CHANNEL: u8 = 0;
const OTHER_CHANNEL: i64 = 2;
/// Chords enabled, as the Set page's toggle turns them on.
const CHORDS_ON: bool = true;

/// A key pressed, as a keyboard sends it.
fn pressed(note: u8) -> KeyMessage {
    KeyMessage::from_bytes(&[NOTE_ON | SENT_CHANNEL, note, VELOCITY]).expect("a note on")
}

/// A key let go, as a keyboard sends it.
fn released(note: u8) -> KeyMessage {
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

/// A setting of the set changed as a person's edit on the Set page changes it.
fn set_on_set<K: ValueKind>(window: &mut UiWindow, setting: &'static Setting<K>, value: K::Value) {
    window
        .session
        .document
        .change_set(|set| set.set(setting, Some(value)).expect("a value it takes"));
    window.session.document.record_edit();
}

/// The window on a melodic pattern's rows view, with the set's Recording given.
fn on_rows(recording: MidiRecording) -> (UiWindow, String) {
    let name = melodic_pattern(&wizard_song());
    let mut window = on_pattern(&name);
    down_into_drawing(&mut window, tabs::GRID);
    set_on_set(&mut window, &MIDI_RECORDING, recording);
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
    set_on_set(&mut window, &MIDI_INPUT_CHANNEL, OTHER_CHANNEL);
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
    set_on_set(&mut window, &CHORDS_ENABLED, CHORDS_ON);
    let chord = written(&window, &name, (step, &[E, C, G]), PlayedSpan::Step);
    play(&mut window, &[E, C, G]);
    assert_eq!(set(&window), chord);
}

/// Keys the Chord row names no chord for are written as the lowest key, the status line saying so.
#[test]
fn a_chord_not_recognized_is_written_as_its_lowest_key() {
    let (mut window, name) = on_rows(MidiRecording::Cursor);
    set_on_set(&mut window, &CHORDS_ENABLED, CHORDS_ON);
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
    set_on_set(&mut window, &MIDI_RECORDING, MidiRecording::StepRecording);
    let document = &window.session.document;
    let shown = shown_pattern(document, window.session.navigation.trail().top()).expect("a page");
    let step = cursor_step(&window);
    let expected = written(&window, &shown.name, (step, &[G]), PlayedSpan::Entry);
    play(&mut window, &[G]);
    assert_eq!(set(&window), expected);
    assert!(cursor_step(&window) > step);
}

/// On a kit pattern a key writes nothing.
#[test]
fn a_key_on_a_kit_pattern_writes_nothing() {
    let mut window = on_kit();
    set_on_set(&mut window, &MIDI_RECORDING, MidiRecording::Cursor);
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
