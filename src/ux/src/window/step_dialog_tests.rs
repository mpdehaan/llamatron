// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The windows of settings drawn as text, the Chord window, the Keyswitch window and the Keyswitch Map: the key that opens
//! each, what a click on what each draws does, and what the view decides of how each looks.

use llamatron_model::commands::command::Command;
use llamatron_model::file::constants::file_format::{ChordSymbol, PatternRowWords, Tension};
use llamatron_music_theory::constants::scales::ScaleTypeWords;
use llamatron_session::input::key::Key;
use llamatron_session::keyswitch_map::MapColumn::Note;
use llamatron_session::keyswitch_map::MapPlace;
use llamatron_session::testing::constants::{G_NOTE, LEGATO, MUTE};
use llamatron_session::testing::reads::Read::{
    DialogOpen, FlyoutOpen, Keyswitches, MapCursor, PickedNote, Slot, Step, TypedName, UndoSteps,
    Unsaved,
};
use llamatron_session::testing::starts::CaseStart::{
    self, ChordDialog, KeyswitchDialog, KeyswitchMap,
};
use llamatron_strings::text::labels::MSG_MAJOR_CHORD_SAID;

use crate::description::subwindow::UiSubwindowDescription;
use crate::testing::constants::LONGEST_KEYSWITCH_NAME;
use crate::testing::UiDescriptionReader;
use crate::window::input::UiClickCount::{Double, Single};
use crate::window::tests::cases::UiAct::{self, Click, Press, Type};
use crate::window::tests::cases::{reader_after, run_in_window, UiCase};
use crate::window::tests::choose;

const CHORD: &str = PatternRowWords::CHORD;
const TENSION: &str = PatternRowWords::TENSION;
const SCALE: &str = PatternRowWords::CHORD_SCALE;
const FLAT_NINTH: &str = Tension::FLAT_NINTH;
const H: UiAct = Press(Key::Character('h'));
const K: UiAct = Press(Key::Character('k'));
const RENAME: UiAct = Press(Key::Character('n'));
const DOWN: UiAct = Press(Key::Down);
const RIGHT: UiAct = Press(Key::Right);
const ENTER: UiAct = Press(Key::Enter);
const LONGEST_NAME: UiAct = Type(LONGEST_KEYSWITCH_NAME);
const COMMON_SCALES: UiAct = Click("[ Common", 0, Single);
/// What a person does in a dialog that could change its size, the key that opens it first.
const SIZE_CASES: &[(CaseStart, &[UiAct])] = &[
    (ChordDialog, &[H, DOWN]),
    (KeyswitchMap, &[K, ENTER]),
    (KeyswitchMap, &[K, RENAME]),
    (KeyswitchMap, &[K, RENAME, LONGEST_NAME, ENTER]),
    (KeyswitchMap, &[K, RENAME, LONGEST_NAME, ENTER, RIGHT, ENTER]),
];

/// One case of what the keys choose in each dialog, the session's tests having the rest, and one of a click on each kind
/// of thing it draws. The Keyswitch Map draws two "(none)" a slot, for its name and for its note.
const CASES: &[UiCase] = &[
    (ChordDialog, &[H, DOWN, ENTER], &[Step(CHORD, ChordSymbol::MAJOR), DialogOpen(false)]),
    (
        ChordDialog,
        &[H, Click(MSG_MAJOR_CHORD_SAID, 0, Single)],
        &[Step(CHORD, ChordSymbol::MAJOR), DialogOpen(true)],
    ),
    (ChordDialog, &[H, DOWN, Click(FLAT_NINTH, 0, Single)], &[Step(TENSION, FLAT_NINTH)]),
    (ChordDialog, &[H, DOWN, Click(FLAT_NINTH, 0, Double)], &[Step(TENSION, FLAT_NINTH)]),
    (ChordDialog, &[H, COMMON_SCALES], &[FlyoutOpen(true)]),
    (
        ChordDialog,
        &[H, COMMON_SCALES, Click("Dorian", 0, Single)],
        &[FlyoutOpen(false), Step(SCALE, ScaleTypeWords::DORIAN)],
    ),
    (KeyswitchDialog, &[K, Press(Key::Space), ENTER], &[Keyswitches(&[0])]),
    (KeyswitchDialog, &[K, Click("□", 1, Single), ENTER], &[Keyswitches(&[1])]),
    (ChordDialog, &[H, ENTER], &[DialogOpen(false), UndoSteps(0), Unsaved(false)]),
    (KeyswitchDialog, &[K, ENTER], &[DialogOpen(false), UndoSteps(0), Unsaved(false)]),
    (
        KeyswitchMap,
        &[K, RENAME, Type(LEGATO), ENTER, Press(Key::Escape)],
        &[Slot(0, LEGATO), DialogOpen(false), UndoSteps(1)],
    ),
    (
        KeyswitchMap,
        &[K, Click("(none)", 7, Single)],
        &[MapCursor(MapPlace { slot: 3, column: Note })],
    ),
    (KeyswitchMap, &[K, Click("(none)", 5, Double)], &[PickedNote(Some(0))]),
    (KeyswitchMap, &[K, Click("(none)", 4, Double), Type(MUTE)], &[TypedName(MUTE)]),
];

#[test]
fn a_dialog_drawn_as_text_takes_its_keys_and_the_clicks_on_what_it_draws() {
    run_in_window(CASES);
}

#[test]
fn a_click_on_a_key_of_the_note_picker_takes_its_note() {
    let lines = reader_after(KeyswitchMap, &[K, ENTER, Click(" G ", 0, Single)]).dialog_lines();
    assert!(lines[1].contains(G_NOTE), "{lines:#?}");
}

#[test]
fn the_keyswitch_map_button_opens_the_map() {
    let mut reader = reader_after(KeyswitchMap, &[]);
    reader.send(choose(Command::KeyswitchMap));
    assert_eq!(reader.subwindow_title(), Some("Keyswitch Map"));
}

/// The lines of the dialog open, and the characters of its widest.
fn size(reader: &UiDescriptionReader) -> (usize, Option<usize>) {
    let lines = reader.dialog_lines();
    (lines.len(), lines.iter().map(|line| line.chars().count()).max())
}

#[test]
fn a_dialog_stays_the_size_it_opened_at_whatever_is_chosen_typed_or_picked_in_it() {
    for (start, acts) in SIZE_CASES {
        let opened = size(&reader_after(*start, &acts[..1]));
        assert_eq!(size(&reader_after(*start, acts)), opened, "{acts:?}");
    }
}

#[test]
fn the_keyswitch_map_shows_an_empty_slot_as_none_and_the_keys_its_note_picker_takes() {
    let lines = reader_after(KeyswitchMap, &[K]).dialog_lines();
    let first_slot: Vec<&str> = lines[1].split_whitespace().collect();
    assert_eq!(first_slot, ["0", "(none)", "(none)", "▾"]);
    let picker = reader_after(KeyswitchMap, &[K, ENTER]).dialog_lines().join("\n");
    for key in ["ESC  close", "←→  note", "↑↓  octave", "ENTER  choose"] {
        assert!(picker.contains(key), "{key} in {picker}");
    }
}

#[test]
fn a_slots_name_is_typed_on_the_maps_last_line_which_is_blank() {
    let reader = reader_after(KeyswitchMap, &[K, RENAME]);
    let is_box_on_last_line = match reader.subwindow() {
        Some(UiSubwindowDescription::Open { text_box: Some(text_box), .. }) => {
            text_box.is_on_last_line
        }
        _ => false,
    };
    assert!(is_box_on_last_line);
    assert_eq!(reader.dialog_lines().last().map(|line| line.trim()), Some(""));
}
