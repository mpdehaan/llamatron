// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The pattern editor's marks of the set's MIDI Input, read and clicked as a person sees and clicks them: the MIDI
//! port with Recording's word and the headphones, a click stepping Recording or turning Audition notes on or off.

use llamatron_core::editing::icon::Icon;
use llamatron_document::testing::fixtures::wizard_song;
use llamatron_model::commands::availability::Availability;
use llamatron_model::commands::command::Command;
use llamatron_strings::text::labels::{
    MSG_AUDITION_MARK, MSG_CONTINUOUS_STEP_RECORDING_MARK, MSG_CURSOR_RECORDING_MARK,
    MSG_RECORDING_OFF_MARK, MSG_STEP_RECORDING_MARK,
};

use super::pattern_edits_tests::{melodic_pattern, on_pattern};
use crate::testing::constants::UNDO_KEY;
use crate::testing::UiDescriptionReader;

/// The page of a melodic pattern, the set as a new set starts.
fn on_melodic_pattern() -> UiDescriptionReader {
    on_pattern(&melodic_pattern(&wizard_song()))
}

fn is_lit(reader: &UiDescriptionReader, command: Command) -> bool {
    let button = reader.placed_button(command).expect("the page has the button");
    button.availability == Availability::Active
}

/// Recording starts off and Audition notes on.
#[test]
fn a_melodic_patterns_editor_shows_the_midi_mark_off_and_the_headphones() {
    let reader = on_melodic_pattern();
    let expected = vec![
        (Icon::MidiPort, MSG_RECORDING_OFF_MARK.to_string()),
        (Icon::Headphones, MSG_AUDITION_MARK.to_string()),
    ];
    assert_eq!(reader.marks(), expected);
    assert!(!is_lit(&reader, Command::MidiRecording), "OFF is not lit");
    assert!(is_lit(&reader, Command::AuditionNotes));
}

#[test]
fn a_click_on_the_midi_mark_steps_recording_through_its_ways() {
    let mut reader = on_melodic_pattern();
    let steps = [
        (MSG_STEP_RECORDING_MARK, true),
        (MSG_CONTINUOUS_STEP_RECORDING_MARK, true),
        (MSG_CURSOR_RECORDING_MARK, true),
        (MSG_RECORDING_OFF_MARK, false),
    ];
    for (word, is_recording) in steps {
        reader.click_placed_button(Command::MidiRecording);
        assert_eq!(reader.marks()[0], (Icon::MidiPort, word.to_string()));
        assert_eq!(is_lit(&reader, Command::MidiRecording), is_recording, "{word}");
    }
}

/// A click on the headphones turns Audition notes off, the headphones slashed, and a second turns it back on.
#[test]
fn a_click_on_the_headphones_turns_audition_notes_off_and_on() {
    let mut reader = on_melodic_pattern();
    for (icon, is_on) in [(Icon::HeadphonesSlashed, false), (Icon::Headphones, true)] {
        reader.click_placed_button(Command::AuditionNotes);
        assert_eq!(reader.marks()[1].0, icon);
        assert_eq!(is_lit(&reader, Command::AuditionNotes), is_on, "{icon:?}");
    }
}

/// A click on a mark changes a global setting, which no undo takes back and which leaves the set with no unsaved
/// changes (3639 A).
#[test]
fn a_click_on_a_mark_is_no_undo_step_and_leaves_the_set_unchanged() {
    let mut reader = on_melodic_pattern();
    reader.click_placed_button(Command::MidiRecording);
    let stepped = reader.marks();
    assert_eq!(stepped[0].1, MSG_STEP_RECORDING_MARK, "the click steps Recording");
    assert!(!reader.has_unsaved_changes(), "the set has no unsaved changes");
    reader.press(UNDO_KEY);
    assert_eq!(reader.marks(), stepped, "Undo leaves Recording as it is");
}
