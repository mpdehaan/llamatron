// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The dialog that picks a step's keyswitches: the
//! instrument's ten slots, numbered from 0, each on or off. Up and Down move, Space turns the slot under the cursor on or
//! off, and a digit turns its own slot on or off wherever the cursor is. ENTER is OK, answering with the slots picked, and
//! ESC is CANCEL, changing nothing; the two are drawn as buttons. Each slot shows the name and the note its instrument
//! gives it, where the instrument is known for certain, and a line above the slots names the instrument or says why none
//! is named. A slot with no note can still be picked: it plays nothing until the instrument gives it one.

use llamatron_names::fill;
use llamatron_strings::{labels, marks, named};

use crate::fields::controls::toggle::Toggle;
use crate::keybindings::{KeyClass, KeyswitchDialog as Keys};
use crate::keys::shown::KeyItem;
use crate::keys::stepping::{arrow_step, stepped_place};
use crate::music::keyswitches::KEYSWITCH_NOTE_WIDTH;
use crate::page_core::app::App;
use crate::page_core::key_table::{always, KeyEntry, KeyPress, KeyTable};
use crate::page_core::page::{Dialog, Keyed, Named};
use crate::screen::drawing::{fit, Align, Style};
use crate::screen::text::Text;
use crate::widgets::controls::button::ButtonRow;
use crate::widgets::panels::dialog::{DialogFrame, TitleKind};
use crate::widgets::panels::table::{Table, TableCell, TableColumn, TableCursor, TableRow};

/// The OK button, the one ENTER presses, so the one drawn selected.
const OK: usize = 0;
/// The slots' two columns: the name, taking the room left, and the note.
const COLUMNS: [TableColumn<'static>; 2] = [
    TableColumn {
        heading: labels::Column::NAME,
        width: None,
        align: Align::Left,
        picks: false,
    },
    TableColumn {
        heading: labels::Column::NOTE,
        width: Some(KEYSWITCH_NOTE_WIDTH),
        align: Align::Left,
        picks: false,
    },
];

/// What takes the slots picked, in order, an empty list for none.
pub type SlotsChosen = dyn Fn(&mut App, Vec<usize>);

/// Answers with the slots picked, or nothing when canceled.
pub struct KeyswitchDialog {
    title: String,
    /// The line over the slots: the instrument's name, or why none is named.
    said: String,
    names: Vec<String>,
    /// Each slot's note as text, nothing where it has none.
    notes: Vec<String>,
    picked: Vec<usize>,
    cursor: usize,
    then: Box<SlotsChosen>,
}

impl KeyswitchDialog {
    pub fn new(
        title: &str,
        said: &str,
        names: Vec<String>,
        notes: Vec<String>,
        picked: Vec<usize>,
        then: Box<SlotsChosen>,
    ) -> KeyswitchDialog {
        KeyswitchDialog {
            title: title.to_string(),
            said: said.to_string(),
            names,
            notes,
            picked,
            cursor: 0,
            then,
        }
    }

    /// Turn a slot on or off.
    fn flip(&mut self, slot: usize) {
        match self.picked.iter().position(|each| *each == slot) {
            Some(place) => {
                self.picked.remove(place);
            }
            None => self.picked.push(slot),
        }
    }

    /// One slot's row: its number and whether it is on, bold when picked; its name, dim where it has no note and is not
    /// picked; and its note, dim.
    fn slot_row(&self, slot: usize) -> TableRow {
        let picked = self.picked.contains(&slot);
        let toggle = Toggle { on: picked };
        let lead = named(
            marks::MSG_KEYSWITCH_SLOT_ROW,
            &[
                (fill::SLOT, slot.into()),
                (fill::TOGGLE, toggle.shown().into()),
            ],
        );
        let name_style = if self.notes[slot].is_empty() && !picked {
            Style::DIM
        } else {
            Style::PLAIN
        };
        TableRow {
            lead,
            lead_style: if picked { Style::BOLD } else { Style::PLAIN },
            cells: vec![
                TableCell {
                    text: self.names[slot].clone(),
                    style: name_style,
                },
                TableCell {
                    text: self.notes[slot].clone(),
                    style: Style::DIM,
                },
            ],
        }
    }

    fn lines(&self, width: usize) -> Vec<Text> {
        let mut lines = vec![
            Text::styled(&fit(&self.said, width), Style::DIM),
            Text::default(),
        ];
        let table = Table {
            columns: &COLUMNS,
            rows: (0..self.names.len())
                .map(|slot| self.slot_row(slot))
                .collect(),
            cursor: TableCursor::Row(Some(self.cursor)),
        };
        lines.extend(table.lines(width));
        lines.push(Text::default());
        lines.extend(ButtonRow::named(labels::MSG_OK_CANCEL_BUTTONS, Some(OK)).boxed_lines());
        lines
    }
}

impl Named for KeyswitchDialog {
    fn name(&self) -> &'static str {
        "KeyswitchDialog"
    }

    fn class(&self) -> &'static KeyClass {
        &Keys::CLASS
    }
}

impl Keyed for KeyswitchDialog {
    fn keys(&self, app: &App) -> Vec<KeyItem> {
        KEYS.keys(self, app)
    }

    fn press(&mut self, app: &mut App, item: &KeyItem, key: &str) {
        if let Some(act) = KEYS.action_for(item) {
            act(self, app, &KeyPress { item, key });
        }
    }
}

impl Dialog for KeyswitchDialog {
    fn box_lines(&self, app: &App, width: usize) -> Vec<Text> {
        // The keys are listed as the dialog binds them, the slot's digits last.
        let keys = self.keys(app);
        DialogFrame::titled(
            &self.title,
            TitleKind::Confirm,
            &|inner| self.lines(inner),
            &keys,
        )
        .drawn(width)
    }
}

/// The dialog's keys: ESC, the arrows along the slots, Space to switch the cursor's, a digit to switch its slot, and
/// ENTER to answer.
static KEYS: KeyTable<KeyswitchDialog> = KeyTable {
    class: &Keys::CLASS,
    table: &[
        KeyEntry {
            binding: &Keys::CANCEL,
            when: always,
            action: |_, app, _| app.go_back(),
        },
        KeyEntry {
            binding: &Keys::MOVE,
            when: always,
            action: |dialog, _, press| dialog.move_cursor(press.key),
        },
        KeyEntry {
            binding: &Keys::FLIP,
            when: always,
            action: |dialog, _, _| dialog.flip(dialog.cursor),
        },
        KeyEntry {
            binding: &Keys::DONE,
            when: always,
            action: |dialog, app, _| dialog.done(app),
        },
        KeyEntry {
            binding: &Keys::TOGGLE_SLOT,
            when: always,
            action: |dialog, _, press| dialog.flip_typed(press.key),
        },
    ],
};

impl KeyswitchDialog {
    /// The cursor on the slot above or below.
    fn move_cursor(&mut self, key: &str) {
        self.cursor = stepped_place(self.cursor, self.names.len(), arrow_step(key));
    }

    /// A digit: the cursor on its slot, and that slot switched.
    fn flip_typed(&mut self, key: &str) {
        if let Ok(slot) = key.parse::<usize>() {
            self.cursor = slot.min(self.names.len().saturating_sub(1));
            self.flip(self.cursor);
        }
    }

    /// ENTER: the dialog closed with the slots picked, in order.
    fn done(&mut self, app: &mut App) {
        app.go_back();
        let mut picked = self.picked.clone();
        picked.sort_unstable();
        (self.then)(app, picked);
    }
}
