// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! An instrument's Keyswitch Map, the session's (`KeyswitchMap`), drawn on the glass as the text UI draws it: the
//! slots' table every keyswitch dialog draws, each slot after its number, the cursor on a slot's name or note; while a
//! slot is renamed, the line asking its name over the box it is typed in; the one-octave note picker laid over it as a
//! fly-out with its keys' legend; OK and Cancel at its foot, the cursor on one where it stands there; and the slot's
//! cell or the picker's key a click lands on.

use llamatron_document::Document;
use llamatron_drawing::drawn::Drawing;
use llamatron_drawing::keyboard::{one_octave_key_at, one_octave_rows, KeyboardView};
use llamatron_drawing::text::{cell_width, Text};
use llamatron_drawing::{fit, Styles, SPACE};
use llamatron_model::commands::command::Command;
use llamatron_model::objects::naming::MAX_NAME_LENGTH;
use llamatron_model::objects::pattern::keyswitches::{note_octave, note_text};
use llamatron_model::objects::setlist::Setlist;
use llamatron_session::keyswitch_dialog::KeyswitchSlots;
use llamatron_session::keyswitch_map::{KeyswitchMap, MapColumn, MapPlace, NOTE_PICKER_LEGEND};
use llamatron_session::open_dialog::DialogSpot;
use llamatron_strings::text::legends;
use llamatron_strings::{fill, marks, messages, named};

use crate::description::subwindow::{UiSubwindowDescription, UiTextBox};
use crate::subwindows::confirmation::answer_command;
use crate::subwindows::keyswitch::{slot_table, UiSlotRow, UiSlotTable, COLUMN_GAP, HEADING_LINES};
use crate::subwindows::step_dialog::{
    drawing_dialog, lay_flyout_over, UiDrawnCursor, BOX_INDENT, BOX_SIDES, BOX_TOP, FLYOUT_SHIFT,
    FLYOUT_TEXT_COLUMN,
};
use crate::window::input::{UiClickCount, UiPointerPress};
use crate::window::targets::{UiTargetId, UiTargetRange};

/// The note picker's lines above its keys: its title and a blank line.
const PICKER_LINES_ABOVE_KEYS: usize = 2;

/// The note column's width, as the text UI's, the mark of its picker in its last character.
const NOTE_WIDTH: usize = 12;

/// The cells the note picker's box takes beyond its lines: its shift right, its sides and the room inside them.
const PICKER_AROUND: usize = FLYOUT_SHIFT + BOX_SIDES + BOX_INDENT;

/// The lines under the table while a slot is renamed: a blank line, the line asking its name, and the line its box
/// stands on.
const PROMPT_LINES: usize = 3;

/// A slot's lead: its number.
fn lead(slot: usize) -> Text {
    Text::plain(&named(marks::MSG_KEYSWITCH_MAP_ROW, &[(fill::SLOT, slot.into())]))
}

/// The map's width in every state, so that it keeps its size as names change and the note picker opens: room for a
/// name of the longest length in its table, and for the picker's title naming the last slot by such a name.
fn map_width(slot_count: usize) -> usize {
    let last = slot_count.saturating_sub(1);
    let longest_name = usize::try_from(MAX_NAME_LENGTH).unwrap_or_default();
    let row = lead(last).cell_len() + longest_name + cell_width(COLUMN_GAP) + NOTE_WIDTH;
    let unnamed = named(
        messages::MSG_KEYSWITCH_NOTE_NAMED_TITLE,
        &[(fill::SLOT, last.into()), (fill::NAME, "".into())],
    );
    row.max(cell_width(&unnamed) + longest_name + PICKER_AROUND)
}

/// A cell of the map: its text, else the mark for none dimmed.
fn map_cell(text: Option<&str>) -> (&str, &'static str) {
    match text {
        Some(text) => (text, Styles::PLAIN),
        None => (marks::MSG_NONE_SHOWN, Styles::DIM),
    }
}

/// A slot's row of the map, as the text UI draws it: its number, its name and its note, the mark for none dimmed where
/// it has none, the note followed by the mark of its picker; the name's cell takes the room the map's width leaves, as
/// the text UI's name column filled its dialog.
fn map_row(slots: &KeyswitchSlots, slot: usize, width: usize) -> UiSlotRow {
    let (name, name_style) = map_cell(slots.name(slot));
    let (note, note_style) = map_cell(slots.note(slot));
    let mark_width = cell_width(marks::MSG_PICKER_MARK);
    let mut note_cell = Text::styled(&fit(note, NOTE_WIDTH - mark_width), note_style);
    note_cell.append(marks::MSG_PICKER_MARK, Styles::DIM);
    let lead = lead(slot);
    let name_room = width.saturating_sub(lead.cell_len() + cell_width(COLUMN_GAP) + NOTE_WIDTH);
    let mut name_cell = Text::styled(name, name_style);
    name_cell.append(&SPACE.repeat(name_room.saturating_sub(cell_width(name))), Styles::PLAIN);
    UiSlotRow { lead, name: name_cell, note: note_cell }
}

/// The map's table of slots, each after its number, as wide as the map.
fn table(map: &KeyswitchMap, setlist: &Setlist) -> UiSlotTable {
    let slots = map.slots(setlist);
    let width = map_width(slots.count());
    let rows: Vec<UiSlotRow> =
        (0..slots.count()).map(|slot| map_row(&slots, slot, width)).collect();
    slot_table(&rows)
}

/// The note picker's lines: its title naming the slot, the octave's keys with the note's lit, the note and its octave,
/// a blank line and its keys' legend broken to the room inside its box.
fn note_picker_lines(map: &KeyswitchMap, setlist: &Setlist, note: i64, width: usize) -> Vec<Text> {
    let (slot, name) = map.slot().unwrap_or_default();
    let title = match name {
        None => named(messages::MSG_KEYSWITCH_NOTE_TITLE, &[(fill::SLOT, slot.into())]),
        Some(name) => named(
            messages::MSG_KEYSWITCH_NOTE_NAMED_TITLE,
            &[(fill::SLOT, slot.into()), (fill::NAME, name.as_str().into())],
        ),
    };
    let mut lines = vec![Text::styled(&title, Styles::BOLD), Text::default()];
    lines.extend(KeyboardView { rows: one_octave_rows(note) }.lines());
    lines.push(Text::default());
    let shown = note_text(setlist, note);
    let note_line = named(messages::MSG_KEYSWITCH_PICKED_NOTE, &[(fill::NOTE, shown.into())]);
    lines.push(Text::plain(&note_line));
    let octave = note_octave(setlist, note);
    let octave_line =
        named(messages::MSG_KEYSWITCH_PICKED_OCTAVE, &[(fill::OCTAVE, octave.into())]);
    lines.push(Text::plain(&octave_line));
    lines.push(Text::default());
    lines.extend(legend_lines(&NOTE_PICKER_LEGEND, width - PICKER_AROUND));
    lines
}

/// A legend of some keys, each key's name and what it does, as the text UI draws one at a dialog's foot, the lines
/// broken where the next key would pass a width. The names are plain: a drawing's inverted cells are its cursor's.
fn legend_lines(keys: &[(&str, &str)], width: usize) -> Vec<Text> {
    let mut lines = Vec::new();
    let mut line = Text::plain(SPACE);
    for (name, what) in keys {
        let label = named(legends::MSG_LEGEND_LABEL, &[(fill::LABEL, (*name).into())]);
        let what = named(legends::MSG_LEGEND_WHAT, &[(fill::WHAT, (*what).into())]);
        if line.cell_len() + cell_width(&label) + cell_width(&what) > width
            && line.cell_len() > SPACE.len()
        {
            lines.push(std::mem::replace(&mut line, Text::plain(SPACE)));
        }
        line.append(&format!("{label}{what}"), Styles::PLAIN);
    }
    lines.push(line);
    lines
}

/// The line asking the name of the slot being renamed.
fn name_prompt(map: &KeyswitchMap) -> Option<Text> {
    map.typed_name()?;
    let (slot, _) = map.slot()?;
    Some(Text::plain(&named(messages::MSG_KEYSWITCH_NAME_PROMPT, &[(fill::SLOT, slot.into())])))
}

/// Where the cursor is drawn: on the cell of the slot it stands on, none while the note picker is open or the cursor
/// stands on an answer button.
fn drawn_cursor(map: &KeyswitchMap, table: &UiSlotTable, width: usize) -> Option<UiDrawnCursor> {
    if map.picked_note().is_some() {
        return None;
    }
    let MapPlace::Cell(slot, column) = map.place() else { return None };
    let line = HEADING_LINES + slot;
    Some(match column {
        MapColumn::Name => {
            UiDrawnCursor { line, column: table.name_start, width: table.name_width }
        }
        MapColumn::Note => UiDrawnCursor {
            line,
            column: table.note_start,
            width: width.saturating_sub(table.note_start).max(1),
        },
    })
}

/// The Keyswitch Map: its title over its table, while a slot is renamed the line asking its name over its box on the
/// map's last line, the note picker over it while open, the cursor marked, and OK and Cancel; as many lines in every
/// state, the most the name's lines or the picker's box needs.
pub fn keyswitch_map_subwindow(map: &KeyswitchMap, document: &Document) -> UiSubwindowDescription {
    let setlist = document.setlist();
    let table = table(map, setlist);
    let width = table.lines.iter().map(Text::cell_len).max().unwrap_or(0);
    let picker = note_picker_lines(map, setlist, map.picked_note().unwrap_or_default(), width);
    let picker_box = picker.len() + BOX_SIDES;
    let mut lines = table.lines.clone();
    lines.resize((table.lines.len() + PROMPT_LINES).max(picker_box), Text::default());
    let prompt_line = lines.len() - PROMPT_LINES + 1;
    if let Some(prompt) = name_prompt(map) {
        lines[prompt_line] = prompt;
    }
    let cursor = drawn_cursor(map, &table, width);
    let drawing = match map.picked_note() {
        Some(_) => lay_flyout_over(lines, &picker, width, picker_box),
        None => Drawing::from_lines(&lines),
    };
    let target = UiTargetId(UiTargetRange::KeyswitchDrawing.first());
    let subwindow = drawing_dialog(map.title(), drawing, target, cursor.as_ref());
    match (map.typed_name(), map.place()) {
        (Some(text), _) => {
            let text_box = UiTextBox {
                target: UiTargetId(UiTargetRange::TextBox.first()),
                text: text.to_string(),
                area: None,
                longest: u32::try_from(MAX_NAME_LENGTH).ok(),
                is_on_last_line: true,
            };
            subwindow.asking(Command::Yes, Some(text_box))
        }
        (None, MapPlace::Button(button)) => subwindow.asking(answer_command(button), None),
        (None, MapPlace::Cell(..)) => subwindow,
    }
}

/// The place of the Keyswitch Map under a press on its drawing: while the note picker is open, the key under it; else
/// the slot's cell under it, its note at or right of the note column, else its name, a double click's second click
/// opening it; none above the slots or below them.
pub fn keyswitch_map_spot(
    map: &KeyswitchMap,
    document: &Document,
    press: &UiPointerPress,
) -> Option<DialogSpot> {
    let cell = press.cell?;
    let (line, column) = (cell.line as usize, cell.column as usize);
    if map.picked_note().is_some() {
        let row = line.checked_sub(BOX_TOP + PICKER_LINES_ABOVE_KEYS)?;
        let pitch_class = one_octave_key_at(row, column.checked_sub(FLYOUT_TEXT_COLUMN)?)?;
        return Some(DialogSpot::NoteKey(pitch_class));
    }
    let table = table(map, document.setlist());
    let slot = line.checked_sub(HEADING_LINES)?;
    let slots = table.lines.len() - HEADING_LINES;
    let column = if column >= table.note_start { MapColumn::Note } else { MapColumn::Name };
    let spot = match press.clicks {
        UiClickCount::Single => DialogSpot::MapCell(slot, column),
        UiClickCount::Double => DialogSpot::OpenMapCell(slot, column),
    };
    (slot < slots).then_some(spot)
}
