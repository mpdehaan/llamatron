// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The buttons of the global MIDI Input on the context bar: what they show, and what a click on each does.

use llamatron_core::editing::icon::Icon;
use llamatron_model::commands::availability::Availability;
use llamatron_model::commands::command::Command;
use llamatron_strings::text::labels::{
    MSG_AUDITION_MARK, MSG_CONTINUOUS_STEP_RECORDING_MARK, MSG_CURSOR_RECORDING_MARK,
    MSG_RECORDING_OFF_MARK, MSG_STEP_RECORDING_MARK,
};

use super::kit_keys_tests::kit;
use crate::testing::constants::UNDO_KEY;
use crate::testing::UiDescriptionReader;

fn is_lit(reader: &UiDescriptionReader, command: Command) -> bool {
    reader.stacked_button(command).availability == Availability::Active
}

/// Recording starts off and Audition notes on.
#[test]
fn arrange_and_a_kits_page_show_recording_off_and_audition_on() {
    let expected = vec![
        (Icon::MidiPort, MSG_RECORDING_OFF_MARK.to_string()),
        (Icon::Headphones, MSG_AUDITION_MARK.to_string()),
    ];
    for reader in [UiDescriptionReader::new(), kit()] {
        assert_eq!(reader.marks(), expected);
        assert!(!is_lit(&reader, Command::MidiRecording), "Recording off is not lit");
        assert!(is_lit(&reader, Command::AuditionNotes));
    }
}

#[test]
fn a_click_on_recording_steps_it_through_its_ways() {
    let mut reader = UiDescriptionReader::new();
    let steps = [
        (MSG_STEP_RECORDING_MARK, true),
        (MSG_CONTINUOUS_STEP_RECORDING_MARK, true),
        (MSG_CURSOR_RECORDING_MARK, true),
        (MSG_RECORDING_OFF_MARK, false),
    ];
    for (word, is_recording) in steps {
        reader.click_stacked_button(Command::MidiRecording);
        assert_eq!(reader.marks()[0], (Icon::MidiPort, word.to_string()));
        assert_eq!(is_lit(&reader, Command::MidiRecording), is_recording, "{word}");
    }
}

/// A click on Audition turns Audition notes off, the headphones slashed, and a second turns it back on.
#[test]
fn a_click_on_audition_turns_audition_notes_off_and_on() {
    let mut reader = UiDescriptionReader::new();
    for (icon, is_on) in [(Icon::HeadphonesSlashed, false), (Icon::Headphones, true)] {
        reader.click_stacked_button(Command::AuditionNotes);
        assert_eq!(reader.marks()[1].0, icon);
        assert_eq!(is_lit(&reader, Command::AuditionNotes), is_on, "{icon:?}");
    }
}

/// A click changes a global setting, which no undo takes back and which leaves the set with no unsaved changes
/// (3639 A).
#[test]
fn a_click_on_recording_is_no_undo_step_and_leaves_the_set_unchanged() {
    let mut reader = UiDescriptionReader::new();
    reader.click_stacked_button(Command::MidiRecording);
    let stepped = reader.marks();
    assert_eq!(stepped[0].1, MSG_STEP_RECORDING_MARK, "the click steps Recording");
    assert!(!reader.has_unsaved_changes(), "the set has no unsaved changes");
    reader.press(UNDO_KEY);
    assert_eq!(reader.marks(), stepped, "Undo leaves Recording as it is");
}
