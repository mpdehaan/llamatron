// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The pattern editor's marks of the set's MIDI Input, read and clicked as a person sees and clicks them: the MIDI
//! port with Recording's word and the headphones, a click stepping Recording or turning Audition notes on or off, and
//! neither shown on a kit pattern.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::icon::Icon;
use llamatron_document::testing::fixtures::wizard_song;
use llamatron_model::commands::command::Command;
use llamatron_model::objects::global::midi_input::{MidiRecording, AUDITION_NOTES, MIDI_RECORDING};
use llamatron_strings::text::labels::{
    MSG_AUDITION_MARK, MSG_CONTINUOUS_STEP_RECORDING_MARK, MSG_CURSOR_RECORDING_MARK,
    MSG_RECORDING_OFF_MARK, MSG_STEP_RECORDING_MARK,
};

use super::kit_keys_tests::on_kit;
use super::pattern_edits_tests::{down_into_drawing, melodic_pattern, on_pattern};
use super::*;
use crate::looks::details::cells;
use crate::testing::UiDescriptionReader;

/// A reader of the window on a melodic pattern's rows view, the set as a new set starts.
fn on_melodic_pattern() -> UiDescriptionReader {
    let mut window = on_pattern(&melodic_pattern(&wizard_song()));
    down_into_drawing(&mut window, tabs::GRID);
    UiDescriptionReader::of(window)
}

/// The set's Recording, as the window holds it.
fn recording(reader: &UiDescriptionReader) -> MidiRecording {
    reader.window().session.document.global().get(&MIDI_RECORDING)
}

/// A melodic pattern's editor shows the MIDI port with OFF, dim, then the headphones, not slashed, as Audition notes
/// starts on (MIDI-1.15).
#[test]
fn a_melodic_patterns_editor_shows_the_midi_mark_off_and_the_headphones() {
    let reader = on_melodic_pattern();
    let expected = vec![
        (Icon::MidiPort, MSG_RECORDING_OFF_MARK.to_string()),
        (Icon::Headphones, MSG_AUDITION_MARK.to_string()),
    ];
    assert_eq!(reader.marks(), expected);
    assert!(reader.is_mark_dim(Command::MidiRecording), "OFF is dim");
    assert!(!reader.is_mark_dim(Command::AuditionNotes));
}

/// A click on the MIDI mark steps Recording to its next way, its word following, after Cursor back to Off; only Off is
/// dim.
#[test]
fn a_click_on_the_midi_mark_steps_recording_through_its_ways() {
    let mut reader = on_melodic_pattern();
    let steps = [
        (MidiRecording::StepRecording, MSG_STEP_RECORDING_MARK),
        (MidiRecording::ContinuousStepRecording, MSG_CONTINUOUS_STEP_RECORDING_MARK),
        (MidiRecording::Cursor, MSG_CURSOR_RECORDING_MARK),
        (MidiRecording::Off, MSG_RECORDING_OFF_MARK),
    ];
    for (way, word) in steps {
        assert!(reader.click_mark(Command::MidiRecording), "the MIDI mark shows");
        assert_eq!(recording(&reader), way);
        assert_eq!(reader.marks()[0], (Icon::MidiPort, word.to_string()));
        assert_eq!(reader.is_mark_dim(Command::MidiRecording), way == MidiRecording::Off);
    }
}

/// The MIDI mark keeps the room of its widest word, CURSOR, whichever of its ways it shows, so that it never changes
/// width as a click steps it; the headphones keep the room of their one word.
#[test]
fn the_midi_mark_keeps_the_room_of_its_widest_word_through_every_way() {
    let mut reader = on_melodic_pattern();
    let words = [
        MSG_RECORDING_OFF_MARK,
        MSG_STEP_RECORDING_MARK,
        MSG_CONTINUOUS_STEP_RECORDING_MARK,
        MSG_CURSOR_RECORDING_MARK,
    ];
    let widest = words.iter().map(|word| cells(word)).max();
    for _ in words {
        assert_eq!(reader.mark_room(Command::MidiRecording), widest, "{:?}", reader.marks());
        assert!(reader.click_mark(Command::MidiRecording));
    }
    assert_eq!(reader.mark_room(Command::AuditionNotes), Some(cells(MSG_AUDITION_MARK)));
}

/// A click on the headphones turns Audition notes off, the headphones slashed, and a second turns it back on.
#[test]
fn a_click_on_the_headphones_turns_audition_notes_off_and_on() {
    let mut reader = on_melodic_pattern();
    let audition = |reader: &UiDescriptionReader| {
        reader.window().session.document.global().get(&AUDITION_NOTES)
    };
    assert!(reader.click_mark(Command::AuditionNotes), "the headphones show");
    assert!(!audition(&reader));
    assert_eq!(reader.marks()[1].0, Icon::HeadphonesSlashed);
    assert!(reader.click_mark(Command::AuditionNotes));
    assert!(audition(&reader));
    assert_eq!(reader.marks()[1].0, Icon::Headphones);
}

/// A click on a mark changes a global setting, which no undo takes back and which leaves the set with no unsaved
/// changes (3639 A).
#[test]
fn a_click_on_a_mark_is_no_undo_step_and_leaves_the_set_unchanged() {
    let mut reader = on_melodic_pattern();
    assert!(reader.click_mark(Command::MidiRecording));
    let stepped = recording(&reader);
    assert_ne!(stepped, MidiRecording::Off, "the click steps Recording");
    assert!(!reader.window().session.document.is_dirty(), "the set has no unsaved changes");
    reader.send(UiUserInput::Action(UiChosenAction { action: Command::Undo }));
    assert_eq!(recording(&reader), stepped, "Undo leaves Recording as it is");
}

/// A kit pattern's editor shows neither mark.
#[test]
fn a_kit_patterns_editor_shows_no_marks() {
    let reader = UiDescriptionReader::of(on_kit());
    assert!(reader.marks().is_empty());
}
