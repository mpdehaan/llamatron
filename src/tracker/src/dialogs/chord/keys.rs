// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Chord dialog's keys: those of its lists, those of an open flyout, and what each does.

use crate::dialogs::chord::{ChordDialog, QUALITY_LIST, SCALE_LIST, TENSION_LIST};
use crate::keybindings::ChordDialog as Keys;
use crate::keys::shown::KeyItem;
use crate::keys::stepping::{arrow_direction, stepped_place, Direction};
use crate::page_core::app::App;
use crate::page_core::key_table::{always, KeyEntry, KeyTable};

/// The keys of the lists: ESC, the arrows, Tab to the next list, ENTER to choose, Space on a tension, and ENTER on a
/// scale's row to open its flyout; which list offers each is `offered_on_list`.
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
            action: |dialog, app, _| dialog.flip_and_show(app),
        },
        KeyEntry {
            binding: &Keys::CHOOSE,
            when: always,
            action: |dialog, app, _| dialog.choose(app),
        },
    ],
};

/// The keys while a scale row's flyout is open: ESC or Left to close it, Up and Down among its kinds, ENTER to choose.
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

/// Whether a list offers a key: ENTER opens a scale's row and chooses on every other list, and Space switches only a
/// tension.
fn is_available_on_list(item: &KeyItem, part: usize) -> bool {
    if item.is(&Keys::OPEN) {
        return part == SCALE_LIST;
    }
    if item.is(&Keys::FLIP) {
        return part == TENSION_LIST;
    }
    if item.is(&Keys::CHOOSE) {
        return part != SCALE_LIST;
    }
    true
}

impl ChordDialog {
    /// The keys of what the dialog shows: an open flyout, or its lists.
    pub(super) fn key_table(&self) -> &'static KeyTable<ChordDialog> {
        if self.flyout.is_some() {
            &FLYOUT
        } else {
            &LIST_KEYS
        }
    }

    /// The keys a list offers, for the list the cursor is on and for sizing the legend to the list with the most.
    pub(super) fn list_keys(&self, part: usize) -> Vec<KeyItem> {
        let mut keys = Vec::new();
        for entry in LIST_KEYS.table {
            let item = KeyItem::of(LIST_KEYS.class, entry.binding);
            if is_available_on_list(&item, part) {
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

    pub(super) fn flip_and_show(&mut self, app: &mut App) {
        self.flip_tension();
        self.show_if_moved(app);
    }

    /// The flyout closed, the choice as it was.
    pub(super) fn close_flyout(&mut self, app: &mut App) {
        self.flyout = None;
        self.show_if_moved(app);
    }

    /// Up and Down among the flyout's kinds; Left closes it.
    pub(super) fn move_in_flyout(&mut self, app: &mut App, key: &str) {
        let Some(row) = self.flyout else {
            return;
        };
        let direction = arrow_direction(key);
        if direction == Direction::Left {
            self.flyout = None;
        } else if direction.is_vertical() {
            let count = Self::kinds_of_row(row).len();
            self.flyout_place = stepped_place(self.flyout_place, count, direction.step());
        }
        self.show_if_moved(app);
    }

    /// ENTER in the flyout: its kind chosen, and the cursor on the qualities.
    pub(super) fn choose_in_flyout(&mut self, app: &mut App) {
        let Some(row) = self.flyout else {
            return;
        };
        self.kind = Some(Self::kinds_of_row(row)[self.flyout_place].to_string());
        self.flyout = None;
        self.part = QUALITY_LIST;
        self.show_if_moved(app);
    }
}
