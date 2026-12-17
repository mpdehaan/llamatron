// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Keyswitch dialog of a pattern's step, the session's (`KeyswitchPicker`), drawn on the glass as the text UI draws
//! it: the line naming the instrument, then each slot with whether the step presses it, its name and its note, with OK
//! and Cancel at its foot; and the slot a click on its drawing flips.

use llamatron_drawing::text::{cell_width, Text};
use llamatron_drawing::{fit, toggle_mark, Styles};
use llamatron_session::keyswitch_dialog::KeyswitchPicker;
use llamatron_session::set_session::SetSession;
use llamatron_strings::labels::ColumnHeadings;
use llamatron_strings::{fill, marks, named};

use crate::description::subwindow::UiSubwindowDescription;
use crate::subwindows::step_dialog::{drawing_dialog, UiDrawnCursor};
use crate::window::input::UiGridCell;
use crate::window::targets::{UiTargetId, UiTargetRange};

/// The lines above the slots: the instrument's, a blank line and the headings'.
const LINES_ABOVE_SLOTS: usize = 3;
const COLUMN_GAP: &str = "  ";

/// The cells a slot's row begins with: its number and whether it is picked.
fn slot_lead(picker: &KeyswitchPicker, slot: usize) -> String {
    let toggle = toggle_mark(picker.is_picked(slot));
    named(
        marks::MSG_KEYSWITCH_SLOT_ROW,
        &[(fill::SLOT, slot.into()), (fill::TOGGLE, toggle.into())],
    )
}

/// The dialog's lines: the instrument's, the headings', and a line of each slot.
fn lines(picker: &KeyswitchPicker) -> Vec<Text> {
    let slots = 0..picker.slot_count();
    let lead = slots.clone().map(|slot| cell_width(&slot_lead(picker, slot))).max().unwrap_or(0);
    let names = slots.clone().map(|slot| cell_width(picker.name(slot)));
    let name_width = names.chain([cell_width(ColumnHeadings::NAME)]).max().unwrap_or(0);
    let mut lines = vec![Text::styled(picker.instrument_text(), Styles::DIM), Text::default()];
    let headings = format!(
        "{}{}{COLUMN_GAP}{}",
        " ".repeat(lead),
        fit(ColumnHeadings::NAME, name_width),
        ColumnHeadings::NOTE
    );
    lines.push(Text::styled(&headings, Styles::BOLD));
    lines.extend(slots.map(|slot| {
        let mut line = Text::plain(&fit(&slot_lead(picker, slot), lead));
        line.append(&fit(picker.name(slot), name_width), Styles::PLAIN);
        line.append(&format!("{COLUMN_GAP}{}", picker.note(slot)), Styles::DIM);
        line
    }));
    lines
}

/// The Keyswitch dialog: its title over its drawing, the cursor marked on its slot, and OK and Cancel.
pub fn keyswitch_subwindow(picker: &KeyswitchPicker) -> UiSubwindowDescription {
    let lines = lines(picker);
    let width = lines.iter().map(Text::cell_len).max().unwrap_or(0);
    let cursor = UiDrawnCursor { line: LINES_ABOVE_SLOTS + picker.cursor(), column: 0, width };
    drawing_dialog(
        picker.title(),
        &lines,
        UiTargetId(UiTargetRange::KeyswitchDrawing.first()),
        &cursor,
    )
}

/// A click on a character of the Keyswitch dialog's drawing flips the slot clicked.
pub fn click_keyswitch(session: &mut SetSession, cell: UiGridCell) {
    if let Some(slot) = (cell.line as usize).checked_sub(LINES_ABOVE_SLOTS) {
        session.toggle_keyswitch_slot(slot);
    }
}
