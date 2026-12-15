// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Chord dialog's keys.

use llamatron_session::chord_dialog::{ChordList, ChordPicker};

use crate::dialogs::chord::ChordDialog;
use crate::keybindings::ChordDialog as Keys;
use crate::keys::shown::KeyItem;
use crate::keys::stepping::{arrow_direction, ArrowDirection};
use crate::page_core::key_table::{always, KeyEntry, KeyTable};
use crate::prelude::*;

pub(super) static LIST_KEYS: KeyTable<ChordDialog> = KeyTable {
    class: &Keys::CLASS,
    table: &[
        KeyEntry {
            binding: &Keys::CANCEL,
            when: always,
            action: |dialog, app, _| dialog.cancel(app),
        },
        KeyEntry {
            binding: &Keys::MOVE,
            when: always,
            action: |dialog, app, press| dialog.move_and_show(app, press.key),
        },
        KeyEntry {
            binding: &Keys::NEXT_LIST,
            when: always,
            action: |dialog, app, _| dialog.act_and_show(app, |picker| picker.next_list()),
        },
        KeyEntry {
            binding: &Keys::OPEN,
            when: always,
            action: |dialog, app, _| dialog.act_and_show(app, |picker| picker.open_scale_row()),
        },
        KeyEntry {
            binding: &Keys::FLIP,
            when: always,
            action: |dialog, app, _| dialog.act_and_show(app, |picker| picker.toggle_tension()),
        },
        KeyEntry {
            binding: &Keys::CHOOSE,
            when: always,
            action: |dialog, app, _| dialog.choose(app),
        },
    ],
};

pub(super) static FLYOUT: KeyTable<ChordDialog> = KeyTable {
    class: &Keys::CLASS,
    table: &[
        KeyEntry {
            binding: &Keys::CLOSE_FLYOUT,
            when: always,
            action: |dialog, app, _| dialog.act_and_show(app, |picker| picker.close_flyout()),
        },
        KeyEntry {
            binding: &Keys::MOVE,
            when: always,
            action: |dialog, app, press| dialog.move_in_flyout(app, press.key),
        },
        KeyEntry {
            binding: &Keys::CHOOSE,
            when: always,
            action: |dialog, app, _| dialog.act_and_show(app, |picker| picker.choose_in_flyout()),
        },
    ],
};

fn is_available_on_list(item: &KeyItem, list: ChordList) -> bool {
    if item.is(&Keys::OPEN) {
        return list == ChordList::Scale;
    }
    if item.is(&Keys::FLIP) {
        return list == ChordList::Tension;
    }
    if item.is(&Keys::CHOOSE) {
        return list != ChordList::Scale;
    }
    true
}

impl ChordDialog {
    pub(super) fn key_table(&self) -> &'static KeyTable<ChordDialog> {
        if self.picker().has_flyout() {
            &FLYOUT
        } else {
            &LIST_KEYS
        }
    }

    pub(super) fn list_keys(&self, list: ChordList) -> Vec<KeyItem> {
        let items = LIST_KEYS.table.iter().map(|entry| KeyItem::of(LIST_KEYS.class, entry.binding));
        items.filter(|item| is_available_on_list(item, list)).collect()
    }

    /// A change of the dialog, which the page under it follows.
    pub(super) fn act_and_show(&mut self, app: &mut App, act: impl FnOnce(&mut ChordPicker)) {
        act(&mut self.options.picker);
        self.show_if_moved(app);
    }

    pub(super) fn move_and_show(&mut self, app: &mut App, key: &str) {
        let direction = arrow_direction(key);
        let by = direction.step().offset() as isize;
        if direction.is_vertical() {
            self.act_and_show(app, |picker| picker.move_row(by));
        } else {
            self.act_and_show(app, |picker| picker.move_list(by));
        }
    }

    pub(super) fn move_in_flyout(&mut self, app: &mut App, key: &str) {
        let direction = arrow_direction(key);
        if direction == ArrowDirection::Left {
            self.act_and_show(app, |picker| picker.close_flyout());
        } else if direction.is_vertical() {
            let by = direction.step().offset() as isize;
            self.act_and_show(app, |picker| picker.move_in_flyout(by));
        }
    }
}
