// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A page's key table: each entry holds a key's binding, when the key is available and what it does. The legend and
//! the key handling both read the one table, so a key is shown exactly where it works.

use crate::keybindings::{Binding, KeyClass};
use crate::keys::shown::KeyItem;
use crate::page_core::app::App;

/// The test of whether a key is available where the page's cursor is now.
pub(crate) type KeyCondition<P> = fn(&P, &App) -> bool;

/// A key pressed on a page or a dialog: its binding, and the key as typed.
pub(crate) struct KeyPress<'a> {
    pub(crate) item: &'a KeyItem,
    pub(crate) key: &'a str,
}

/// The function a key runs on the page and the set, given the key press.
pub(crate) type KeyAction<P> = fn(&mut P, &mut App, &KeyPress<'_>);

/// One entry of a key table: a key's binding, when it is available, and its action.
pub(crate) struct KeyEntry<P: 'static> {
    pub(crate) binding: &'static Binding,
    pub(crate) when: KeyCondition<P>,
    pub(crate) action: KeyAction<P>,
}

/// The condition of a key that is available wherever its table is used.
pub(crate) fn always<P>(_page: &P, _app: &App) -> bool {
    true
}

/// A table of the keys of one key class, for one of a page's modes.
pub(crate) struct KeyTable<P: 'static> {
    pub(crate) class: &'static KeyClass,
    pub(crate) table: &'static [KeyEntry<P>],
}

impl<P> KeyTable<P> {
    /// The keys available where the page's cursor is now.
    pub(crate) fn keys(&self, page: &P, app: &App) -> Vec<KeyItem> {
        let mut keys = Vec::new();
        for entry in self.table {
            if (entry.when)(page, app) {
                keys.push(KeyItem::of(self.class, entry.binding));
            }
        }
        keys
    }

    /// The action of a key, if the table has an entry for it.
    pub(crate) fn action_for(&self, item: &KeyItem) -> Option<KeyAction<P>> {
        let entry = self.table.iter().find(|entry| item.is(entry.binding))?;
        Some(entry.action)
    }
}

/// The key tables of a mode whose keys come from several classes, in the order the legend lists them, since the
/// legend puts a class's keys in its own order only within each run of them.
pub(crate) struct KeyTableGroup<P: 'static>(pub(crate) &'static [&'static KeyTable<P>]);

impl<P> KeyTableGroup<P> {
    /// The keys available where the page's cursor is now, group by group.
    pub(crate) fn keys(&self, page: &P, app: &App) -> Vec<KeyItem> {
        let mut keys = Vec::new();
        for group in self.0 {
            keys.extend(group.keys(page, app));
        }
        keys
    }

    /// The action of a key, if one of the group's tables has an entry for it.
    pub(crate) fn action_for(&self, item: &KeyItem) -> Option<KeyAction<P>> {
        self.0.iter().find_map(|group| group.action_for(item))
    }
}
