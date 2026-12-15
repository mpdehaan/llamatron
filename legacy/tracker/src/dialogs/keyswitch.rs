// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Picks the keyswitches of a step: the session's dialog (`KeyswitchPicker`) drawn as a table in a box.

use llamatron_session::drawing::{fit, Align, Styles};
use llamatron_session::keyswitch_dialog::KeyswitchPicker;
use llamatron_session::music::keyswitches::KEYSWITCH_NOTE_WIDTH;

use crate::keybindings::{KeyClass, KeyswitchDialog as Keys};
use crate::keys::shown::KeyItem;
use crate::keys::stepping::arrow_step;
use crate::page_core::key_table::{always, KeyEntry, KeyPress, KeyTable};
use crate::page_core::page::{Dialog, HasKeyClass, Keyed};
use crate::prelude::*;
use crate::widgets::controls::button::ButtonRow;
use crate::widgets::panels::dialog::{DialogFrame, TitleKind};
use crate::widgets::panels::table::{Table, TableCell, TableColumn, TableCursor, TableRow};

const OK: usize = 0;
const COLUMNS: [TableColumn<'static>; 2] = [
    TableColumn {
        heading: labels::ColumnHeadings::NAME,
        width: None,
        align: Align::Left,
        picks: false,
    },
    TableColumn {
        heading: labels::ColumnHeadings::NOTE,
        width: Some(KEYSWITCH_NOTE_WIDTH),
        align: Align::Left,
        picks: false,
    },
];

pub(crate) type OnSlotsChosen = dyn Fn(&mut App, Vec<usize>);

pub(crate) struct KeyswitchDialog {
    picker: KeyswitchPicker,
    then: Box<OnSlotsChosen>,
}

impl KeyswitchDialog {
    pub(crate) fn new(picker: KeyswitchPicker, then: Box<OnSlotsChosen>) -> KeyswitchDialog {
        KeyswitchDialog { picker, then }
    }

    fn slot_row(&self, slot: usize) -> TableRow {
        let picked = self.picker.is_picked(slot);
        let note = self.picker.note(slot);
        let name_style = if note.is_empty() && !picked { Styles::DIM } else { Styles::PLAIN };
        TableRow {
            lead: self.picker.slot_lead(slot),
            lead_style: if picked { Styles::BOLD } else { Styles::PLAIN },
            cells: vec![
                TableCell { text: self.picker.name(slot).to_string(), style: name_style },
                TableCell { text: note.to_string(), style: Styles::DIM },
            ],
        }
    }

    fn lines(&self, width: usize) -> Vec<Text> {
        let instrument = fit(self.picker.instrument_text(), width);
        let mut lines = vec![Text::styled(&instrument, Styles::DIM), Text::default()];
        let table = Table {
            columns: &COLUMNS,
            rows: (0..self.picker.slot_count()).map(|slot| self.slot_row(slot)).collect(),
            cursor: TableCursor::Row(Some(self.picker.cursor())),
        };
        lines.extend(table.lines(width));
        lines.push(Text::default());
        lines.extend(ButtonRow::named(labels::MSG_OK_CANCEL_BUTTONS, Some(OK)).boxed_lines());
        lines
    }
}

impl HasKeyClass for KeyswitchDialog {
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
            self.picker.title(),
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
        KeyEntry { binding: &Keys::CANCEL, when: always, action: |_, app, _| app.go_back() },
        KeyEntry {
            binding: &Keys::MOVE,
            when: always,
            action: |dialog, _, press| {
                dialog.picker.move_cursor(arrow_step(press.key).offset() as isize);
            },
        },
        KeyEntry {
            binding: &Keys::FLIP,
            when: always,
            action: |dialog, _, _| dialog.picker.toggle_slot(dialog.picker.cursor()),
        },
        KeyEntry { binding: &Keys::DONE, when: always, action: |dialog, app, _| dialog.done(app) },
        KeyEntry {
            binding: &Keys::TOGGLE_SLOT,
            when: always,
            action: |dialog, _, press| {
                if let Ok(slot) = press.key.parse::<usize>() {
                    dialog.picker.toggle_slot(slot);
                }
            },
        },
    ],
};

impl KeyswitchDialog {
    fn done(&mut self, app: &mut App) {
        app.go_back();
        (self.then)(app, self.picker.picked());
    }
}
