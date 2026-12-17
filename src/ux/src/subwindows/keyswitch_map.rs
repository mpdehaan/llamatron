// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! An instrument's Keyswitch Map, the session's (`KeyswitchMap`), drawn on the glass as the text UI draws it: the
//! slots' table every keyswitch dialog draws, each slot after its number, the cursor on a slot's name or note; while a
//! slot is renamed, the line asking its name over the box it is typed in; the one-octave note picker laid over it as a
//! fly-out; OK and Cancel at its foot, the cursor on one where it stands there; and the slot's cell a click lands on.

use llamatron_document::Document;
use llamatron_drawing::keyboard::{one_octave_rows, KeyboardView};
use llamatron_drawing::text::Text;
use llamatron_drawing::Styles;
use llamatron_model::commands::command::Command;
use llamatron_model::objects::naming::MAX_NAME_LENGTH;
use llamatron_model::objects::pattern::keyswitches::{note_octave, note_text};
use llamatron_model::objects::setlist::Setlist;
use llamatron_session::keyswitch_map::{KeyswitchMap, MapColumn, MapPlace};
use llamatron_session::open_dialog::DialogSpot;
use llamatron_strings::{fill, marks, messages, named};

use crate::description::subwindow::{UiSubwindowDescription, UiTextBox};
use crate::subwindows::confirmation::answer_command;
use crate::subwindows::keyswitch::{slot_table, UiSlotTable, HEADING_LINES};
use crate::subwindows::step_dialog::{
    drawing_dialog, lay_flyout_over, UiDrawnCursor, BOX_INDENT, BOX_SIDES, FLYOUT_SHIFT,
};
use crate::window::input::UiGridCell;
use crate::window::targets::{UiTargetId, UiTargetRange};

/// The map's table of slots, each after its number.
fn table(map: &KeyswitchMap, setlist: &Setlist) -> UiSlotTable {
    let slots = map.slots(setlist);
    let leads: Vec<String> = (0..slots.count())
        .map(|slot| named(marks::MSG_KEYSWITCH_MAP_ROW, &[(fill::SLOT, slot.into())]))
        .collect();
    slot_table(&leads, &slots)
}

/// The note picker's lines: its title naming the slot, the octave's keys with the note's lit, the note and its octave.
fn note_picker_lines(map: &KeyswitchMap, setlist: &Setlist, note: i64) -> Vec<Text> {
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

/// The Keyswitch Map: its title over its table, the name's line and box while a slot is renamed, the note picker over
/// it while open, the cursor marked, and OK and Cancel.
pub fn keyswitch_map_subwindow(map: &KeyswitchMap, document: &Document) -> UiSubwindowDescription {
    let setlist = document.setlist();
    let table = table(map, setlist);
    let mut lines = table.lines.clone();
    if let Some(prompt) = name_prompt(map) {
        lines.extend([Text::default(), prompt]);
    }
    let picker = map.picked_note().map(|note| note_picker_lines(map, setlist, note));
    let picker_width = picker.iter().flatten().map(Text::cell_len).max().unwrap_or(0);
    let around = FLYOUT_SHIFT + BOX_SIDES + BOX_INDENT;
    let drawn = lines.iter().map(Text::cell_len).max().unwrap_or(0);
    let width = drawn.max(picker.as_ref().map_or(0, |_| picker_width + around));
    let cursor = drawn_cursor(map, &table, width);
    if let Some(picker) = picker {
        lay_flyout_over(&mut lines, &picker, width, picker.len() + BOX_SIDES);
    }
    let target = UiTargetId(UiTargetRange::KeyswitchDrawing.first());
    let subwindow = drawing_dialog(map.title(), &lines, target, cursor.as_ref());
    match (map.typed_name(), map.place()) {
        (Some(text), _) => {
            let text_box = UiTextBox {
                target: UiTargetId(UiTargetRange::TextBox.first()),
                text: text.to_string(),
                area: None,
                longest: u32::try_from(MAX_NAME_LENGTH).ok(),
            };
            subwindow.asking(Command::Yes, Some(text_box))
        }
        (None, MapPlace::Button(button)) => subwindow.asking(answer_command(button), None),
        (None, MapPlace::Cell(..)) => subwindow,
    }
}

/// The slot's cell under a character of the Keyswitch Map's drawing: its note at or right of the note column, else its
/// name; none above the slots or below them.
pub fn keyswitch_map_spot(
    map: &KeyswitchMap,
    document: &Document,
    cell: UiGridCell,
) -> Option<DialogSpot> {
    let table = table(map, document.setlist());
    let slot = (cell.line as usize).checked_sub(HEADING_LINES)?;
    let slots = table.lines.len() - HEADING_LINES;
    let column =
        if cell.column as usize >= table.note_start { MapColumn::Note } else { MapColumn::Name };
    (slot < slots).then_some(DialogSpot::MapCell(slot, column))
}
