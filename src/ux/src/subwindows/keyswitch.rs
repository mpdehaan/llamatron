// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The table of an instrument's keyswitch slots every keyswitch dialog draws, as the text UI draws it: the headings,
//! then each slot after its lead with its name and its note; the Keyswitch dialog of a pattern's step, the session's
//! (`KeyswitchPicker`), drawn on the glass with it under the line naming the instrument, each slot's lead saying whether
//! the step presses it, with OK and Cancel at its foot; and the slot a click on its drawing lands on.

use llamatron_drawing::drawn::Drawing;
use llamatron_drawing::text::{cell_width, Text};
use llamatron_drawing::{fit, toggle_mark, Styles};
use llamatron_session::keyswitch_dialog::KeyswitchPicker;
use llamatron_session::open_dialog::DialogSpot;
use llamatron_strings::labels::ColumnHeadings;
use llamatron_strings::{fill, marks, named};

use crate::description::subwindow::UiSubwindowDescription;
use crate::subwindows::step_dialog::{drawing_dialog, UiDrawnCursor};
use crate::window::input::UiGridCell;
use crate::window::targets::{UiTargetId, UiTargetRange};

/// The lines above the step dialog's table: the instrument's and a blank line.
const LINES_ABOVE_TABLE: usize = 2;
/// The table's lines above its slots: the headings'.
pub const HEADING_LINES: usize = 1;
pub const COLUMN_GAP: &str = "  ";

/// The table of keyswitch slots drawn: its lines, the headings' first, and where its name and note columns start and
/// how wide its name column is, in characters.
pub struct UiSlotTable {
    pub lines: Vec<Text>,
    pub name_start: usize,
    pub name_width: usize,
    pub note_start: usize,
}

/// A slot's row of the table as a dialog shows it: its lead, its name's cell and its note's cell, each in its style.
pub struct UiSlotRow {
    pub lead: Text,
    pub name: Text,
    pub note: Text,
}

/// The table of some slots' rows: the headings, then a line of each slot with its lead, its name and its note.
pub fn slot_table(rows: &[UiSlotRow]) -> UiSlotTable {
    let lead = rows.iter().map(|row| row.lead.cell_len()).max().unwrap_or(0);
    let names = rows.iter().map(|row| row.name.cell_len());
    let name_width = names.chain([cell_width(ColumnHeadings::NAME)]).max().unwrap_or(0);
    let headings = format!(
        "{}{}{COLUMN_GAP}{}",
        " ".repeat(lead),
        fit(ColumnHeadings::NAME, name_width),
        ColumnHeadings::NOTE
    );
    let mut lines = vec![Text::styled(&headings, Styles::BOLD)];
    lines.extend(rows.iter().map(|row| {
        let mut line = row.lead.clone();
        line.append(&" ".repeat(lead - row.lead.cell_len()), Styles::PLAIN);
        line.append_text(&row.name);
        line.append(&" ".repeat(name_width - row.name.cell_len()), Styles::PLAIN);
        line.append(COLUMN_GAP, Styles::PLAIN);
        line.append_text(&row.note);
        line
    }));
    let note_start = lead + name_width + cell_width(COLUMN_GAP);
    UiSlotTable { lines, name_start: lead, name_width, note_start }
}

/// A step dialog's slot's row, as the text UI draws it: its number and whether it is picked, bold where it is; its
/// name, the mark for none where it has none, dim where it has no note and is not picked; its note dim, blank for none.
fn slot_row(picker: &KeyswitchPicker, slot: usize) -> UiSlotRow {
    let (slots, is_picked) = (picker.slots(), picker.is_picked(slot));
    let toggle = toggle_mark(is_picked);
    let lead = named(
        marks::MSG_KEYSWITCH_SLOT_ROW,
        &[(fill::SLOT, slot.into()), (fill::TOGGLE, toggle.into())],
    );
    let note = slots.note(slot);
    let name_style = if note.is_none() && !is_picked { Styles::DIM } else { Styles::PLAIN };
    UiSlotRow {
        lead: Text::styled(&lead, if is_picked { Styles::BOLD } else { Styles::PLAIN }),
        name: Text::styled(slots.name(slot).unwrap_or(marks::MSG_NONE_SHOWN), name_style),
        note: Text::styled(note.unwrap_or_default(), Styles::DIM),
    }
}

/// The Keyswitch dialog: its title over the instrument's line and the slots' table, the cursor marked on its slot, and
/// OK and Cancel.
pub fn keyswitch_subwindow(picker: &KeyswitchPicker) -> UiSubwindowDescription {
    let rows: Vec<UiSlotRow> =
        (0..picker.slots().count()).map(|slot| slot_row(picker, slot)).collect();
    let table = slot_table(&rows);
    let mut lines = vec![Text::styled(picker.instrument_text(), Styles::DIM), Text::default()];
    lines.extend(table.lines);
    let width = lines.iter().map(Text::cell_len).max().unwrap_or(0);
    let line = LINES_ABOVE_TABLE + HEADING_LINES + picker.cursor();
    let cursor = UiDrawnCursor { line, column: 0, width };
    drawing_dialog(
        picker.title(),
        Drawing::from_lines(&lines),
        UiTargetId(UiTargetRange::KeyswitchDrawing.first()),
        Some(&cursor),
    )
}

/// The slot on the line of a character of the Keyswitch dialog's drawing; none above the slots.
pub fn keyswitch_spot(cell: UiGridCell) -> Option<DialogSpot> {
    let above = LINES_ABOVE_TABLE + HEADING_LINES;
    (cell.line as usize).checked_sub(above).map(DialogSpot::Slot)
}
