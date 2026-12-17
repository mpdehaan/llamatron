// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! An instrument's Keyswitch Map, as the text UI's dialog had it, done by keys and clicks on a track's Instrument side:
//! K or the Keyswitch map button opens it; N renames a slot in its box; ENTER opens the one-octave note picker, whose
//! arrows move the note and whose ENTER takes it; Bksp empties a slot; OK writes the map as one undo step, and Cancel
//! or ESC leaves the instrument as it was; ESC closes the note picker alone; a click on a slot's note puts the cursor
//! there, and a double click opens its note picker, or on its name its box; a click on a picker's key takes its note;
//! an empty slot shows none for its name and note, and the picker its keys' legend.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_drawing::drawn::Role;
use llamatron_model::commands::command::Command;
use llamatron_model::objects::instrument::named_keyswitch::{NamedKeyswitch, NAME, NOTE};
use llamatron_model::objects::instrument::KEYSWITCHES;
use llamatron_model::objects::naming::MAX_NAME_LENGTH;
use llamatron_model::values::tables::note::SHARP_NAMES;
use llamatron_session::input::key::Key;
use llamatron_session::keyswitch_map::{KeyswitchMap, MapColumn, MapPlace, NOTE_PICKER_LEGEND};
use llamatron_session::open_dialog::{AnswerButton, OpenDialog};
use llamatron_strings::labels::MSG_INSTRUMENT_SIDE;
use llamatron_strings::marks::{MSG_NONE_SHOWN, MSG_PICKER_MARK};
use llamatron_strings::synths::MSG_INSTRUMENT_SETTINGS_TAB;
use llamatron_strings::text::legends::{MSG_LEGEND_LABEL, MSG_LEGEND_WHAT};
use llamatron_strings::{fill, named};

use crate::description::drawing::UiDrawing;
use crate::description::page::UiPageDescription;
use crate::description::subwindow::{UiSubwindowDescription, UiTextBox};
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

/// The open dialog's drawing.
fn drawing(reader: &UiDescriptionReader) -> Option<&UiDrawing> {
    match reader.subwindow()? {
        UiSubwindowDescription::Open { look, .. } => match look.as_ref() {
            UiPageDescription::Details(details) => details.grid.as_ref(),
            _ => None,
        },
        _ => None,
    }
}

/// A click, or a double click's two, on a character of the open dialog's drawing.
fn click_in_drawing(reader: &mut UiDescriptionReader, cell: UiGridCell, clicks: UiClickCount) {
    let target = drawing(reader).and_then(|grid| grid.target).expect("the map's drawing");
    let button = UiPointerButton::Main;
    let presses = match clicks {
        UiClickCount::Single => vec![UiClickCount::Single],
        UiClickCount::Double => vec![UiClickCount::Single, UiClickCount::Double],
    };
    for clicks in presses {
        let press = UiPointerPress { target, button, clicks, cell: Some(cell) };
        reader.send(UiUserInput::Pointer(press));
    }
}

/// The character of a slot's cell: its name's just right of its number, its note's the mark of its picker at the
/// line's end.
fn slot_cell(reader: &UiDescriptionReader, slot: usize, column: MapColumn) -> UiGridCell {
    let (heading_lines, name_column) = (1, 6);
    let line = drawing(reader).and_then(|grid| grid.drawing.lines.get(slot + heading_lines));
    let line_end = line.map(|line| line.trim_end().chars().count()).unwrap_or_default();
    let column = match column {
        MapColumn::Name => name_column,
        MapColumn::Note => line_end.saturating_sub(1),
    };
    let to_u32 = |number: usize| u32::try_from(number).unwrap_or_default();
    UiGridCell { line: to_u32(slot + heading_lines), column: to_u32(column) }
}

/// The open dialog's drawing's size: its lines, and the characters of its widest.
fn drawing_size(reader: &UiDescriptionReader) -> (usize, usize) {
    let lines = drawing(reader).map(|grid| grid.drawing.lines.clone()).unwrap_or_default();
    (lines.len(), lines.iter().map(|line| line.chars().count()).max().unwrap_or_default())
}

#[test]
fn the_map_keeps_its_size_as_its_note_picker_opens_and_closes() {
    let mut reader = open_map();
    let closed = drawing_size(&reader);
    reader.press(Key::Enter);
    assert!(map(&reader).and_then(KeyswitchMap::picked_note).is_some(), "the note picker opens");
    assert_eq!(drawing_size(&reader), closed, "the picker opens inside the map");
    reader.press(Key::Escape);
    assert_eq!(drawing_size(&reader), closed, "the map is as it was");
}

/// The open dialog's box to type in, where it has one.
fn text_box(reader: &UiDescriptionReader) -> Option<&UiTextBox> {
    match reader.subwindow()? {
        UiSubwindowDescription::Open { text_box, .. } => text_box.as_ref(),
        _ => None,
    }
}

#[test]
fn a_slots_name_box_stands_on_the_maps_blank_last_line_so_the_map_keeps_its_size() {
    let mut reader = open_map();
    let closed = drawing_size(&reader);
    reader.press(RENAME_KEY);
    assert_eq!(drawing_size(&reader), closed, "the map keeps its size as its box opens");
    let is_on_last_line = text_box(&reader).map(|text_box| text_box.is_on_last_line);
    assert_eq!(is_on_last_line, Some(true), "the box stands on the map's last line");
    let last_line =
        drawing(&reader).and_then(|grid| grid.drawing.lines.last()).cloned().unwrap_or_default();
    assert_eq!(last_line.trim(), "", "the map leaves its last line blank for the box");
}

#[test]
fn the_map_keeps_its_size_as_a_slot_takes_a_name_of_the_longest_length() {
    let mut reader = open_map();
    let closed = drawing_size(&reader);
    let letter = "m";
    let longest = letter.repeat(usize::try_from(MAX_NAME_LENGTH).unwrap_or_default());
    reader.press(RENAME_KEY);
    assert_eq!(drawing_size(&reader), closed, "the line asking the name fits the map");
    assert!(reader.type_in_box(&longest), "the box takes the name typed");
    reader.press(Key::Enter);
    assert_eq!(drawing_size(&reader), closed, "the longest name fits the map");
    reader.press(Key::Right);
    reader.press(Key::Enter);
    assert!(map(&reader).and_then(KeyswitchMap::picked_note).is_some(), "the note picker opens");
    assert_eq!(drawing_size(&reader), closed, "the picker titled by the longest name fits the map");
}

#[test]
fn a_click_on_a_slots_note_puts_the_cursor_there() {
    let mut reader = open_map();
    let slot = 3;
    let cell = slot_cell(&reader, slot, MapColumn::Note);
    click_in_drawing(&mut reader, cell, UiClickCount::Single);
    let place = map(&reader).map(KeyswitchMap::place);
    assert_eq!(place, Some(MapPlace::Cell(slot, MapColumn::Note)), "the cursor stands on the note");
}

#[test]
fn a_slot_with_no_name_or_note_shows_none_for_each_and_its_note_the_mark_of_its_picker() {
    let reader = open_map();
    let heading_lines = 1;
    let name_and_note = 2;
    let line = drawing(&reader).and_then(|grid| grid.drawing.lines.get(heading_lines)).cloned();
    let line = line.expect("the first slot's line");
    assert_eq!(line.matches(MSG_NONE_SHOWN).count(), name_and_note, "{line}");
    assert!(line.trim_end().ends_with(MSG_PICKER_MARK), "{line}");
}

#[test]
fn an_empty_slots_none_is_drawn_dim_as_the_text_ui_drew_it() {
    let reader = open_map();
    let grid = drawing(&reader).expect("the map's drawing");
    let first_slot = slot_cell(&reader, 0, MapColumn::Name).line;
    let line = grid.drawing.lines.get(first_slot as usize).cloned().unwrap_or_default();
    let dim_texts: Vec<String> = grid
        .drawing
        .runs_of(Role::Remark)
        .filter(|span| span.line == first_slot)
        .map(|span| line.chars().skip(span.column as usize).take(span.width as usize).collect())
        .collect();
    let nones = dim_texts.iter().filter(|text| text.trim() == MSG_NONE_SHOWN).count();
    let name_and_note = 2;
    assert_eq!(nones, name_and_note, "{dim_texts:?} in {line}");
}

#[test]
fn a_double_click_on_a_slots_note_opens_its_note_picker() {
    let mut reader = open_map();
    let slot = 2;
    let cell = slot_cell(&reader, slot, MapColumn::Note);
    click_in_drawing(&mut reader, cell, UiClickCount::Double);
    let place = map(&reader).map(KeyswitchMap::place);
    assert_eq!(place, Some(MapPlace::Cell(slot, MapColumn::Note)), "the cursor stands on the note");
    assert!(map(&reader).and_then(KeyswitchMap::picked_note).is_some(), "the note picker opens");
}

#[test]
fn a_double_click_on_a_slots_name_opens_its_box() {
    let mut reader = open_map();
    let slot = 2;
    let cell = slot_cell(&reader, slot, MapColumn::Name);
    click_in_drawing(&mut reader, cell, UiClickCount::Double);
    let place = map(&reader).map(KeyswitchMap::place);
    assert_eq!(place, Some(MapPlace::Cell(slot, MapColumn::Name)), "the cursor stands on the name");
    assert!(map(&reader).is_some_and(|map| map.typed_name().is_some()), "the slot's box opens");
}

/// The character of a white key's name under the note picker's keys, by its pitch class.
fn key_name_cell(reader: &UiDescriptionReader, pitch_class: usize) -> UiGridCell {
    let name = format!(" {} ", SHARP_NAMES[pitch_class]);
    let lines = drawing(reader).map(|grid| grid.drawing.lines.clone()).unwrap_or_default();
    let found = lines.iter().enumerate().find_map(|(line, text)| {
        let at = text.find(&name)?;
        let column = text[..at].chars().count() + 1;
        Some(UiGridCell { line: u32::try_from(line).ok()?, column: u32::try_from(column).ok()? })
    });
    found.expect("the key's name under the picker's keys")
}

#[test]
fn a_click_on_a_key_of_the_note_picker_takes_its_note() {
    let mut reader = open_map();
    reader.press(Key::Enter);
    let opened = map(&reader).and_then(KeyswitchMap::picked_note).expect("the note picker opens");
    let g = 7;
    let g_key = key_name_cell(&reader, g);
    click_in_drawing(&mut reader, g_key, UiClickCount::Single);
    assert_eq!(
        map(&reader).and_then(KeyswitchMap::picked_note),
        None,
        "the click closes the picker"
    );
    down_to_ok(&mut reader);
    reader.press(Key::Enter);
    let written = written_map(&reader).unwrap_or_default();
    let first = written.first().cloned().flatten().and_then(|slot| slot.own(&NOTE));
    let octave = i64::try_from(SHARP_NAMES.len()).unwrap_or_default();
    let g_of_the_octave = opened - opened.rem_euclid(octave) + g as i64;
    assert_eq!(first, Some(g_of_the_octave), "the key's note in the picker's octave is written");
}

#[test]
fn the_note_picker_shows_its_keys_legend() {
    let mut reader = open_map();
    reader.press(Key::Enter);
    let text = drawing(&reader).map(|grid| grid.drawing.lines.join("\n")).unwrap_or_default();
    for (name, what) in NOTE_PICKER_LEGEND {
        let entry = format!(
            "{}{}",
            named(MSG_LEGEND_LABEL, &[(fill::LABEL, name.into())]),
            named(MSG_LEGEND_WHAT, &[(fill::WHAT, what.into())]).trim_end()
        );
        assert!(text.contains(&entry), "{entry} in {text}");
    }
}
