// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! An instrument's Keyswitch Map, as the text UI's dialog had it, done by keys and clicks on a track's Instrument side:
//! K or the Keyswitch map button opens it; N renames a slot in its box; ENTER opens the one-octave note picker, whose
//! arrows move the note and whose ENTER takes it; Bksp empties a slot; OK writes the map as one undo step, and Cancel
//! or ESC leaves the instrument as it was; ESC closes the note picker alone; a click on a slot's note puts the cursor
//! there.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_model::commands::command::Command;
use llamatron_model::objects::instrument::named_keyswitch::{NamedKeyswitch, NAME, NOTE};
use llamatron_model::objects::instrument::KEYSWITCHES;
use llamatron_session::input::key::Key;
use llamatron_session::keyswitch_map::{KeyswitchMap, MapColumn, MapPlace};
use llamatron_session::open_dialog::{AnswerButton, OpenDialog};
use llamatron_strings::labels::MSG_INSTRUMENT_SIDE;
use llamatron_strings::synths::MSG_INSTRUMENT_SETTINGS_TAB;

use crate::description::page::UiPageDescription;
use crate::description::subwindow::UiSubwindowDescription;
use crate::testing::constants::TEST_TRACK;
use crate::testing::UiDescriptionReader;
use crate::window::input::{
    UiClickCount, UiGridCell, UiPointerButton, UiPointerPress, UiUserInput,
};
use crate::window::tests::choose;

/// The keys these tests press, each by what it does here.
const KEYSWITCH_MAP_KEY: Key = Key::Character('k');
const RENAME_KEY: Key = Key::Character('n');
const UNDO_KEY: Key = Key::Control('z');

/// A track's Instrument side opened on its settings, by clicks.
fn instrument_side() -> UiDescriptionReader {
    let mut reader = UiDescriptionReader::new();
    assert!(reader.click(TEST_TRACK, UiClickCount::Double), "the track opens");
    assert!(reader.click(MSG_INSTRUMENT_SIDE, UiClickCount::Single));
    assert!(reader.click(MSG_INSTRUMENT_SETTINGS_TAB, UiClickCount::Single));
    reader
}

/// The Keyswitch Map opened on a track's Instrument side by K.
fn open_map() -> UiDescriptionReader {
    let mut reader = instrument_side();
    reader.press(KEYSWITCH_MAP_KEY);
    assert!(map(&reader).is_some(), "K opens the Keyswitch Map");
    reader
}

/// The Keyswitch Map open, where it is.
fn map(reader: &UiDescriptionReader) -> Option<&KeyswitchMap> {
    match reader.window().session.dialog()? {
        OpenDialog::KeyswitchMap(map) => Some(map),
        _ => None,
    }
}

/// The keyswitch map of the instrument the Instrument side shown plays through, as the set holds it.
fn written_map(reader: &UiDescriptionReader) -> Option<Vec<Option<NamedKeyswitch>>> {
    let instrument = reader.window().session.sounding_instrument()?;
    reader.window().session.document.setlist().instrument(&instrument)?.own(&KEYSWITCHES)
}

/// Down pressed until the cursor stands on OK, under the slots.
fn down_to_ok(reader: &mut UiDescriptionReader) {
    while map(reader).is_some_and(|map| matches!(map.place(), MapPlace::Cell(..))) {
        reader.press(Key::Down);
    }
    let place = map(reader).map(KeyswitchMap::place);
    assert_eq!(place, Some(MapPlace::Button(AnswerButton::Yes)), "Down reaches OK");
}

/// N on the first slot, a name typed in its box and taken by ENTER.
fn rename_first_slot(reader: &mut UiDescriptionReader) -> &'static str {
    let name = "legato";
    reader.press(RENAME_KEY);
    assert!(map(reader).is_some_and(|map| map.typed_name().is_some()), "N opens the slot's box");
    assert!(reader.type_in_box(name), "the box takes the name typed");
    reader.press(Key::Enter);
    name
}

#[test]
fn k_and_the_keyswitch_map_button_open_the_instruments_keyswitch_map() {
    let mut reader = open_map();
    let title = map(&reader).map(|map| map.title().to_string()).unwrap_or_default();
    let shown = match reader.subwindow() {
        Some(UiSubwindowDescription::Open { title, .. }) => title.clone(),
        _ => String::new(),
    };
    assert_eq!(shown, title, "the dialog is titled as the map");
    reader.press(Key::Escape);
    assert!(map(&reader).is_none(), "ESC closes it");
    reader.send(choose(Command::KeyswitchMap));
    assert!(map(&reader).is_some(), "the Keyswitch map button opens it");
}

#[test]
fn n_renames_a_slot_in_its_box_and_ok_writes_the_map_as_one_undo_step() {
    let mut reader = open_map();
    let name = rename_first_slot(&mut reader);
    down_to_ok(&mut reader);
    reader.press(Key::Enter);
    assert!(map(&reader).is_none(), "OK closes the map");
    let written = written_map(&reader).unwrap_or_default();
    let first = written.first().cloned().flatten().and_then(|slot| slot.own(&NAME));
    assert_eq!(first.as_deref(), Some(name), "the slot's name is written");
    reader.press(UNDO_KEY);
    assert_eq!(written_map(&reader), None, "one undo takes the map away");
}

#[test]
fn enter_opens_the_note_picker_whose_arrows_move_the_note_and_whose_enter_takes_it() {
    let mut reader = open_map();
    reader.press(Key::Enter);
    let opened = map(&reader).and_then(KeyswitchMap::picked_note).expect("the note picker opens");
    reader.press(Key::Right);
    reader.press(Key::Up);
    let semitone_and_octave = 13;
    let moved = map(&reader).and_then(KeyswitchMap::picked_note);
    assert_eq!(moved, Some(opened + semitone_and_octave), "Right a semitone, Up an octave");
    reader.press(Key::Enter);
    assert_eq!(map(&reader).and_then(KeyswitchMap::picked_note), None, "ENTER closes the picker");
    down_to_ok(&mut reader);
    reader.press(Key::Enter);
    let written = written_map(&reader).unwrap_or_default();
    let first = written.first().cloned().flatten().and_then(|slot| slot.own(&NOTE));
    assert_eq!(first, moved, "the note taken is written to the slot");
}

#[test]
fn esc_closes_the_note_picker_alone_leaving_the_slot_as_it_was() {
    let mut reader = open_map();
    reader.press(Key::Enter);
    reader.press(Key::Right);
    reader.press(Key::Escape);
    assert!(map(&reader).is_some(), "the map stays open");
    assert_eq!(map(&reader).and_then(KeyswitchMap::picked_note), None, "the picker closes");
    down_to_ok(&mut reader);
    reader.press(Key::Enter);
    assert_eq!(written_map(&reader), None, "no note was taken");
}

#[test]
fn bksp_empties_the_slot_under_the_cursor() {
    let mut reader = open_map();
    rename_first_slot(&mut reader);
    reader.press(Key::Backspace);
    assert!(map(&reader).is_some(), "the map stays open");
    down_to_ok(&mut reader);
    reader.press(Key::Enter);
    assert_eq!(written_map(&reader), None, "the emptied slot leaves no map");
}

#[test]
fn cancel_and_esc_leave_the_instrument_as_it_was() {
    let mut reader = open_map();
    rename_first_slot(&mut reader);
    down_to_ok(&mut reader);
    reader.press(Key::Right);
    reader.press(Key::Enter);
    assert!(map(&reader).is_none(), "Cancel closes the map");
    assert_eq!(written_map(&reader), None, "Cancel writes nothing");
    reader.press(KEYSWITCH_MAP_KEY);
    rename_first_slot(&mut reader);
    reader.press(Key::Escape);
    assert!(map(&reader).is_none(), "ESC closes the map");
    assert_eq!(written_map(&reader), None, "ESC writes nothing");
}

/// A click on a character of the open dialog's drawing.
fn click_in_drawing(reader: &mut UiDescriptionReader, cell: UiGridCell) {
    let target = match reader.subwindow() {
        Some(UiSubwindowDescription::Open { look, .. }) => match look.as_ref() {
            UiPageDescription::Details(details) => {
                details.grid.as_ref().and_then(|grid| grid.target)
            }
            _ => None,
        },
        _ => None,
    };
    let target = target.expect("the map's drawing");
    let (button, clicks) = (UiPointerButton::Main, UiClickCount::Single);
    reader.send(UiUserInput::Pointer(UiPointerPress { target, button, clicks, cell: Some(cell) }));
}

#[test]
fn a_click_on_a_slots_note_puts_the_cursor_there() {
    let mut reader = open_map();
    let (slot, heading_lines, far_right) = (3, 1, 40);
    let line = u32::try_from(slot + heading_lines).unwrap_or_default();
    click_in_drawing(&mut reader, UiGridCell { line, column: far_right });
    let place = map(&reader).map(KeyswitchMap::place);
    assert_eq!(place, Some(MapPlace::Cell(slot, MapColumn::Note)), "the cursor stands on the note");
}
