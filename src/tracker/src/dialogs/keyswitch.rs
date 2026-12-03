// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Picks the keyswitches of a step.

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

const OK: usize = 0;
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

pub type SlotsChosen = dyn Fn(&mut App, Vec<usize>);

pub struct KeyswitchDialog {
    title: String,
    instrument_text: String,
    names: Vec<String>,
    notes: Vec<String>,
    picked: Vec<usize>,
    cursor: usize,
    then: Box<SlotsChosen>,
}

impl KeyswitchDialog {
    pub fn new(
        title: &str,
        instrument_text: &str,
        names: Vec<String>,
        notes: Vec<String>,
        picked: Vec<usize>,
        then: Box<SlotsChosen>,
    ) -> KeyswitchDialog {
        KeyswitchDialog {
            title: title.to_string(),
            instrument_text: instrument_text.to_string(),
            names,
            notes,
            picked,
            cursor: 0,
            then,
        }
    }

    fn toggle_slot(&mut self, slot: usize) {
        match self.picked.iter().position(|each| *each == slot) {
            Some(place) => {
                self.picked.remove(place);
            }
            None => self.picked.push(slot),
        }
    }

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
            Text::styled(&fit(&self.instrument_text, width), Style::DIM),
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
            action: |dialog, _, _| dialog.toggle_slot(dialog.cursor),
        },
        KeyEntry {
            binding: &Keys::DONE,
            when: always,
            action: |dialog, app, _| dialog.done(app),
        },
        KeyEntry {
            binding: &Keys::TOGGLE_SLOT,
            when: always,
            action: |dialog, _, press| dialog.toggle_slot_typed(press.key),
        },
    ],
};

impl KeyswitchDialog {
    fn move_cursor(&mut self, key: &str) {
        self.cursor = stepped_place(self.cursor, self.names.len(), arrow_step(key));
    }

    fn toggle_slot_typed(&mut self, key: &str) {
        if let Ok(slot) = key.parse::<usize>() {
            self.cursor = slot.min(self.names.len().saturating_sub(1));
            self.toggle_slot(self.cursor);
        }
    }

    fn done(&mut self, app: &mut App) {
        app.go_back();
        let mut picked = self.picked.clone();
        picked.sort_unstable();
        (self.then)(app, picked);
    }
}
