// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Keyswitch dialog of a pattern's step, the session's (`KeyswitchPicker`), drawn on the glass as the text UI draws
//! it: the line naming the instrument, then each slot with whether the step presses it, its name and its note, with OK
//! and Cancel at its foot. Up and Down move the cursor, Space or a click on a slot flips it, a digit flips its slot,
//! and ENTER or OK writes the slots picked to the step; Cancel, ESC or a click outside leaves the step as it was.

use llamatron_document::Document;
use llamatron_drawing::text::{cell_width, Text};
use llamatron_drawing::{fit, toggle_mark, Styles};
use llamatron_model::objects::pattern::step_rows::StepWrite;
use llamatron_session::input::key::Key;
use llamatron_session::keyswitch_dialog::{step_keyswitch_dialog, KeyswitchPicker};
use llamatron_strings::labels::ColumnHeadings;
use llamatron_strings::{fill, marks, named};

use crate::description::subwindow::UiSubwindowDescription;
use crate::subwindows::confirmation::UiAnswer;
use crate::subwindows::step_dialog::{drawing_dialog, UiDrawnCursor};
use crate::window::input::UiGridCell;
use crate::window::targets::{UiTargetId, UiTargetRange};

/// The lines above the slots: the instrument's, a blank line and the headings'.
const LINES_ABOVE_SLOTS: usize = 3;
const COLUMN_GAP: &str = "  ";

/// The Keyswitch dialog open on a step of a pattern.
#[derive(Clone, Debug, PartialEq)]
pub struct UiKeyswitchDialog {
    picker: KeyswitchPicker,
    pattern: String,
    step: usize,
}

impl UiKeyswitchDialog {
    /// The dialog on a step of a pattern, the slots of the instrument playing it offered.
    pub fn of(document: &Document, pattern: &str, step: usize) -> UiKeyswitchDialog {
        let picker = step_keyswitch_dialog(document, pattern, None, step);
        UiKeyswitchDialog { picker, pattern: pattern.to_string(), step }
    }

    /// The cells a slot's row begins with: its number and whether it is picked.
    fn slot_lead(&self, slot: usize) -> String {
        let toggle = toggle_mark(self.picker.is_picked(slot));
        named(
            marks::MSG_KEYSWITCH_SLOT_ROW,
            &[(fill::SLOT, slot.into()), (fill::TOGGLE, toggle.into())],
        )
    }

    fn lines(&self) -> Vec<Text> {
        let picker = &self.picker;
        let slots = 0..picker.slot_count();
        let lead = slots.clone().map(|slot| cell_width(&self.slot_lead(slot))).max().unwrap_or(0);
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
            let mut line = Text::plain(&fit(&self.slot_lead(slot), lead));
            line.append(&fit(picker.name(slot), name_width), Styles::PLAIN);
            line.append(&format!("{COLUMN_GAP}{}", picker.note(slot)), Styles::DIM);
            line
        }));
        lines
    }

    /// The dialog: its title over its drawing, the cursor marked on its slot, and OK and Cancel.
    pub fn subwindow(&self) -> UiSubwindowDescription {
        let lines = self.lines();
        let width = lines.iter().map(Text::cell_len).max().unwrap_or(0);
        let cursor =
            UiDrawnCursor { line: LINES_ABOVE_SLOTS + self.picker.cursor(), column: 0, width };
        drawing_dialog(
            self.picker.title(),
            &lines,
            UiTargetId(UiTargetRange::KeyswitchDrawing.first()),
            &cursor,
        )
    }

    /// A key: Up and Down move the cursor, Space flips its slot, a digit flips that slot; YES for ENTER.
    pub fn press(&mut self, key: Key) -> Option<UiAnswer> {
        match key {
            Key::Up => self.picker.move_cursor(-1),
            Key::Down => self.picker.move_cursor(1),
            Key::Space => self.picker.toggle_slot(self.picker.cursor()),
            Key::Enter => return Some(UiAnswer::Yes),
            _ => {
                if let Some(slot) =
                    key.character().and_then(|digit| digit.to_string().parse::<usize>().ok())
                {
                    self.picker.toggle_slot(slot);
                }
            }
        }
        None
    }

    /// A click on the dialog's drawing flips the slot clicked; whether it was on the dialog's drawing.
    pub fn click(&mut self, target: UiTargetId, cell: Option<UiGridCell>) -> bool {
        if target != UiTargetId(UiTargetRange::KeyswitchDrawing.first()) {
            return false;
        }
        let slot = cell.and_then(|cell| (cell.line as usize).checked_sub(LINES_ABOVE_SLOTS));
        if let Some(slot) = slot {
            self.picker.toggle_slot(slot);
        }
        true
    }

    /// The dialog answered: YES gives back the slots picked as written to the step; NO leaves it as it was.
    pub fn answer(&self, answer: UiAnswer) -> Option<StepWrite> {
        let rows = self.picker.step_rows();
        (answer != UiAnswer::No).then(|| StepWrite {
            name: self.pattern.clone(),
            step: self.step,
            rows,
        })
    }
}
