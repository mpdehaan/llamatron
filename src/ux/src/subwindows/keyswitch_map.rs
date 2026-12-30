// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! An instrument's Keyswitch Map, the session's (`KeyswitchMap`), drawn on the glass: the table of its slots, each slot
//! after its number, the cursor on a slot's name or note; while a slot is renamed, the line asking its name over the box
//! it is typed in; the one-octave note picker laid over it as a fly-out with its keys' legend; and the slot's cell or the
//! picker's key a click lands on.

use llamatron_drawing::drawn::{Drawing, DOTS_ACROSS};
use llamatron_drawing::keyboard::Keyboard;
use llamatron_drawing::text::{cell_width, Text};
use llamatron_drawing::{fit, Styles, SPACE};
use llamatron_model::objects::naming::{MAX_NAME_LENGTH, NAME_LIMIT};
use llamatron_model::objects::pattern::keyswitches::{note_octave, note_text};
use llamatron_session::keyswitch_map::{KeyswitchMap, MapColumn, MapPlace, NOTE_PICKER_LEGEND};
use llamatron_session::keyswitch_slots::KeyswitchSlots;
use llamatron_session::open_dialog::DialogSpot;
use llamatron_strings::labels::ColumnHeadings;
use llamatron_strings::text::legends;
use llamatron_strings::{fill, marks, messages, named};

use crate::description::subwindow::{UiSubwindowDescription, UiTextBox};
use crate::subwindows::drawn_window::{
    drawing_window, lay_flyout_over, UiDrawnCursor, BOX_INDENT, BOX_SIDES, BOX_TOP, FLYOUT_SHIFT,
    FLYOUT_TEXT_COLUMN,
};
use crate::window::input::{UiClickCount, UiPointerPress};
use crate::window::targets::{UiTargetId, UiTargetRange};

/// The table's lines above its slots: the headings'.
const HEADING_LINES: usize = 1;
const COLUMN_GAP: &str = "  ";

/// The note picker's lines above its keys: its title and a blank line.
const PICKER_LINES_ABOVE_KEYS: usize = 2;

/// The note column's width, as the text UI's, the mark of its picker in its last character.
const NOTE_WIDTH: usize = 12;

/// The cells the note picker's box takes beyond its lines: its shift right, its sides and the room inside them.
const PICKER_AROUND: usize = FLYOUT_SHIFT + BOX_SIDES + BOX_INDENT;

/// The lines under the table while a slot is renamed: a blank line, the line asking its name, and the line its box
/// stands on.
const PROMPT_LINES: usize = 3;

/// The table of keyswitch slots drawn: its lines, the headings' first, and where its name and note columns start and
/// how wide its name column is, in characters.
struct UiSlotTable {
    lines: Vec<Text>,
    name_start: usize,
    name_width: usize,
    note_start: usize,
}

/// A slot's row of the table: its lead, its name's cell and its note's cell, each in its style.
struct UiSlotRow {
    lead: Text,
    name: Text,
    note: Text,
}

/// The table of some slots' rows: the headings, then a line of each slot with its lead, its name and its note.
fn slot_table(rows: &[UiSlotRow]) -> UiSlotTable {
    let lead = rows.iter().map(|row| row.lead.cell_len()).max().unwrap_or(0);
    let names = rows.iter().map(|row| row.name.cell_len());
    let name_width = names.chain([cell_width(ColumnHeadings::NAME)]).max().unwrap_or(0);
    let headings = format!(
        "{}{}{COLUMN_GAP}{}",
        SPACE.repeat(lead),
        fit(ColumnHeadings::NAME, name_width),
        ColumnHeadings::NOTE
    );
    let mut lines = vec![Text::styled(&headings, Styles::BOLD)];
    lines.extend(rows.iter().map(|row| {
        let mut line = row.lead.clone();
        line.append(&SPACE.repeat(lead - row.lead.cell_len()), Styles::PLAIN);
        line.append_text(&row.name);
        line.append(&SPACE.repeat(name_width - row.name.cell_len()), Styles::PLAIN);
        line.append(COLUMN_GAP, Styles::PLAIN);
        line.append_text(&row.note);
        line
    }));
    let note_start = lead + name_width + cell_width(COLUMN_GAP);
    UiSlotTable { lines, name_start: lead, name_width, note_start }
}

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
fn table(map: &KeyswitchMap) -> UiSlotTable {
    let slots = map.slots();
    let width = map_width(slots.count());
    let rows: Vec<UiSlotRow> =
        (0..slots.count()).map(|slot| map_row(&slots, slot, width)).collect();
    slot_table(&rows)
}

/// The note picker's lines: its title naming the slot, those its keyboard is drawn over, the note and its octave, a blank
/// line and its keys' legend broken to the room inside its box.
fn note_picker_lines(map: &KeyswitchMap, note: i64, width: usize) -> Vec<Text> {
    let slot = map.place().slot;
    let title = match map.slot_name() {
        None => named(messages::MSG_KEYSWITCH_NOTE_TITLE, &[(fill::SLOT, slot.into())]),
        Some(name) => named(
            messages::MSG_KEYSWITCH_NOTE_NAMED_TITLE,
            &[(fill::SLOT, slot.into()), (fill::NAME, name.as_str().into())],
        ),
    };
    let mut lines = vec![Text::styled(&title, Styles::BOLD), Text::default()];
    lines.extend(Keyboard::from_note(note).lines());
    lines.push(Text::default());
    let shown = note_text(note);
    let note_line = named(messages::MSG_KEYSWITCH_PICKED_NOTE, &[(fill::NOTE, shown.into())]);
    lines.push(Text::plain(&note_line));
    let octave = note_octave(note);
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
    let slot = map.place().slot;
    Some(Text::plain(&named(messages::MSG_KEYSWITCH_NAME_PROMPT, &[(fill::SLOT, slot.into())])))
}

/// Where the cursor is drawn: on the cell of the slot it is on, none while the note picker is open.
fn drawn_cursor(map: &KeyswitchMap, table: &UiSlotTable, width: usize) -> Option<UiDrawnCursor> {
    if map.picked_note().is_some() {
        return None;
    }
    let MapPlace { slot, column } = map.place();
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

/// The Keyswitch Map: its table, while a slot is renamed the line asking its name over its box on the map's last line,
/// the note picker over it while open, and the cursor marked; as many lines in every state, the most the name's lines or
/// the picker's box needs.
pub fn keyswitch_map_subwindow(map: &KeyswitchMap) -> UiSubwindowDescription {
    let table = table(map);
    let width = table.lines.iter().map(Text::cell_len).max().unwrap_or(0);
    let picker = note_picker_lines(map, map.picked_note().unwrap_or_default(), width);
    let picker_box = picker.len() + BOX_SIDES;
    let mut lines = table.lines.clone();
    lines.resize((table.lines.len() + PROMPT_LINES).max(picker_box), Text::default());
    let prompt_line = lines.len() - PROMPT_LINES + 1;
    if let Some(prompt) = name_prompt(map) {
        lines[prompt_line] = prompt;
    }
    let cursor = drawn_cursor(map, &table, width);
    let drawing = match map.picked_note() {
        Some(note) => {
            let mut drawing = lay_flyout_over(lines, &picker, width, picker_box);
            let keys_at = (BOX_TOP + PICKER_LINES_ABOVE_KEYS, FLYOUT_TEXT_COLUMN);
            Keyboard::from_note(note).add_shapes(&mut drawing, keys_at);
            drawing
        }
        None => Drawing::from_lines(&lines),
    };
    let target = UiTargetId(UiTargetRange::KeyswitchDrawing.first());
    let name_box = map.typed_name().map(|name| UiTextBox {
        target: UiTargetId(UiTargetRange::TextBox.first()),
        text: name.to_string(),
        area: None,
        longest: NAME_LIMIT.longest(),
        is_on_last_line: true,
    });
    drawing_window(messages::MSG_KEYSWITCH_MAP_TITLE, drawing, target, cursor.as_ref())
        .with_text_box(name_box)
}

/// The place of the Keyswitch Map under a press on its drawing: a key or a slot's cell, else the drawing; none off the
/// drawing.
pub fn keyswitch_map_spot(map: &KeyswitchMap, press: &UiPointerPress) -> Option<DialogSpot> {
    let is_on_drawing = press.target == UiTargetId(UiTargetRange::KeyswitchDrawing.first());
    is_on_drawing.then(|| drawn_spot(map, press).unwrap_or(DialogSpot::Drawing))
}

/// What a press on the Keyswitch Map's drawing is on: while the note picker is open, the key under it; else the slot's
/// cell under it, its note at or right of the note column, else its name, a double click's second click opening it; none
/// above the slots or below them.
fn drawn_spot(map: &KeyswitchMap, press: &UiPointerPress) -> Option<DialogSpot> {
    let cell = press.cell?;
    let (line, column) = (cell.line as usize, cell.column as usize);
    if let Some(note) = map.picked_note() {
        let line = line.checked_sub(BOX_TOP + PICKER_LINES_ABOVE_KEYS)?;
        let x = cell.x().checked_sub(FLYOUT_TEXT_COLUMN as u32 * DOTS_ACROSS)?;
        return Keyboard::from_note(note).key_at(line, x).map(DialogSpot::NoteKey);
    }
    let table = table(map);
    let slot = line.checked_sub(HEADING_LINES)?;
    let slots = table.lines.len() - HEADING_LINES;
    let column = if column >= table.note_start { MapColumn::Note } else { MapColumn::Name };
    let place = MapPlace { slot, column };
    let spot = match press.clicks {
        UiClickCount::Single => DialogSpot::MapCell(place),
        UiClickCount::Double => DialogSpot::OpenMapCell(place),
    };
    (slot < slots).then_some(spot)
}
