// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Chord dialog's keys.

use crate::dialogs::chord::{ChordDialog, QUALITY_LIST, SCALE_LIST, TENSION_LIST};
use crate::keybindings::ChordDialog as Keys;
use crate::keys::shown::KeyItem;
use crate::keys::stepping::{arrow_direction, stepped_place, ArrowDirection};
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
            action: |dialog, app, _| dialog.next_list_and_show(app),
        },
        KeyEntry {
            binding: &Keys::OPEN,
            when: always,
            action: |dialog, app, _| dialog.open_and_show(app),
        },
        KeyEntry {
            binding: &Keys::FLIP,
            when: always,
            action: |dialog, app, _| dialog.toggle_and_show(app),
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
            action: |dialog, app, _| dialog.close_flyout(app),
        },
        KeyEntry {
            binding: &Keys::MOVE,
            when: always,
            action: |dialog, app, press| dialog.move_in_flyout(app, press.key),
        },
        KeyEntry {
            binding: &Keys::CHOOSE,
            when: always,
            action: |dialog, app, _| dialog.choose_in_flyout(app),
        },
    ],
};

fn is_available_on_list(item: &KeyItem, list: usize) -> bool {
    if item.is(&Keys::OPEN) {
        return list == SCALE_LIST;
    }
    if item.is(&Keys::FLIP) {
        return list == TENSION_LIST;
    }
    if item.is(&Keys::CHOOSE) {
        return list != SCALE_LIST;
    }
    true
}

impl ChordDialog {
    pub(super) fn key_table(&self) -> &'static KeyTable<ChordDialog> {
        if self.flyout.is_some() {
            &FLYOUT
        } else {
            &LIST_KEYS
        }
    }

    pub(super) fn list_keys(&self, list: usize) -> Vec<KeyItem> {
        let mut keys = Vec::new();
        for entry in LIST_KEYS.table {
            let item = KeyItem::of(LIST_KEYS.class, entry.binding);
            if is_available_on_list(&item, list) {
                keys.push(item);
            }
        }
        keys
    }

    pub(super) fn move_and_show(&mut self, app: &mut App, key: &str) {
        self.move_cursor(arrow_direction(key));
        self.show_if_moved(app);
    }

    pub(super) fn next_list_and_show(&mut self, app: &mut App) {
        self.next_list();
        self.show_if_moved(app);
    }

    pub(super) fn open_and_show(&mut self, app: &mut App) {
        self.open_scale_row();
        self.show_if_moved(app);
    }

    pub(super) fn toggle_and_show(&mut self, app: &mut App) {
        self.toggle_tension();
        self.show_if_moved(app);
    }

    pub(super) fn close_flyout(&mut self, app: &mut App) {
        self.flyout = None;
        self.show_if_moved(app);
    }

    pub(super) fn move_in_flyout(&mut self, app: &mut App, key: &str) {
        let Some(row) = self.flyout else {
            return;
        };
        let direction = arrow_direction(key);
        if direction == ArrowDirection::Left {
            self.flyout = None;
        } else if direction.is_vertical() {
            let count = Self::scale_types_in_row(row).len();
            self.flyout_row = stepped_place(self.flyout_row, count, direction.step());
        }
        self.show_if_moved(app);
    }

    pub(super) fn choose_in_flyout(&mut self, app: &mut App) {
        let Some(row) = self.flyout else {
            return;
        };
        self.kind = Some(Self::scale_types_in_row(row)[self.flyout_row].to_string());
        self.flyout = None;
        self.list = QUALITY_LIST;
        self.show_if_moved(app);
    }
}
