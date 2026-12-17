// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The table of an instrument's keyswitch slots every keyswitch dialog draws, as the text UI draws it: the headings,
//! then each slot after its lead with its name and its note; the Keyswitch dialog of a pattern's step, the session's
//! (`KeyswitchPicker`), drawn on the glass with it under the line naming the instrument, each slot's lead saying whether
//! the step presses it, with OK and Cancel at its foot; and the slot a click on its drawing lands on.

use llamatron_drawing::text::{cell_width, Text};
use llamatron_drawing::{fit, toggle_mark, Styles};
use llamatron_session::keyswitch_dialog::{KeyswitchPicker, KeyswitchSlots};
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
const COLUMN_GAP: &str = "  ";

/// The table of keyswitch slots drawn: its lines, the headings' first, and where its name and note columns start and
/// how wide its name column is, in characters.
pub struct UiSlotTable {
    pub lines: Vec<Text>,
    pub name_start: usize,
    pub name_width: usize,
    pub note_start: usize,
}

/// The table of some slots, each after its lead: the headings, then a line of each slot with its name and its note.
pub fn slot_table(leads: &[String], slots: &KeyswitchSlots) -> UiSlotTable {
    let rows = 0..slots.count();
    let lead = leads.iter().map(|lead| cell_width(lead)).max().unwrap_or(0);
    let names = rows.clone().map(|slot| cell_width(slots.name(slot)));
    let name_width = names.chain([cell_width(ColumnHeadings::NAME)]).max().unwrap_or(0);
    let headings = format!(
        "{}{}{COLUMN_GAP}{}",
        " ".repeat(lead),
        fit(ColumnHeadings::NAME, name_width),
        ColumnHeadings::NOTE
    );
    let mut lines = vec![Text::styled(&headings, Styles::BOLD)];
    lines.extend(rows.zip(leads).map(|(slot, slot_lead)| {
        let mut line = Text::plain(&fit(slot_lead, lead));
        line.append(&fit(slots.name(slot), name_width), Styles::PLAIN);
        line.append(&format!("{COLUMN_GAP}{}", slots.note(slot)), Styles::DIM);
        line
    }));
    let note_start = lead + name_width + cell_width(COLUMN_GAP);
    UiSlotTable { lines, name_start: lead, name_width, note_start }
}

/// The cells a step dialog's slot's row begins with: its number and whether it is picked.
fn slot_lead(picker: &KeyswitchPicker, slot: usize) -> String {
    let toggle = toggle_mark(picker.is_picked(slot));
    named(
        marks::MSG_KEYSWITCH_SLOT_ROW,
        &[(fill::SLOT, slot.into()), (fill::TOGGLE, toggle.into())],
    )
}

/// The Keyswitch dialog: its title over the instrument's line and the slots' table, the cursor marked on its slot, and
/// OK and Cancel.
pub fn keyswitch_subwindow(picker: &KeyswitchPicker) -> UiSubwindowDescription {
    let leads: Vec<String> =
        (0..picker.slots().count()).map(|slot| slot_lead(picker, slot)).collect();
    let table = slot_table(&leads, picker.slots());
    let mut lines = vec![Text::styled(picker.instrument_text(), Styles::DIM), Text::default()];
    lines.extend(table.lines);
    let width = lines.iter().map(Text::cell_len).max().unwrap_or(0);
    let line = LINES_ABOVE_TABLE + HEADING_LINES + picker.cursor();
    let cursor = UiDrawnCursor { line, column: 0, width };
    drawing_dialog(
        picker.title(),
        &lines,
        UiTargetId(UiTargetRange::KeyswitchDrawing.first()),
        Some(&cursor),
    )
}

/// The slot on the line of a character of the Keyswitch dialog's drawing; none above the slots.
pub fn keyswitch_spot(cell: UiGridCell) -> Option<DialogSpot> {
    let above = LINES_ABOVE_TABLE + HEADING_LINES;
    (cell.line as usize).checked_sub(above).map(DialogSpot::Slot)
}
