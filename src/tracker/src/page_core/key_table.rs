// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Tables of a page's keys. The legend and the key handling both use them, so a key is listed only
//! where it works.

use crate::keybindings::{Binding, KeyClass};
use crate::keys::shown::KeyItem;
use crate::page_core::app::App;

pub(crate) type KeyCondition<P> = fn(&P, &App) -> bool;

pub(crate) struct KeyPress<'a> {
    pub(crate) item: &'a KeyItem,
    pub(crate) key: &'a str,
}

pub(crate) type KeyAction<P> = fn(&mut P, &mut App, &KeyPress<'_>);

pub(crate) struct KeyEntry<P: 'static> {
    pub(crate) binding: &'static Binding,
    pub(crate) when: KeyCondition<P>,
    pub(crate) action: KeyAction<P>,
}

pub(crate) fn always<P>(_page: &P, _app: &App) -> bool {
    true
}

pub(crate) struct KeyTable<P: 'static> {
    pub(crate) class: &'static KeyClass,
    pub(crate) table: &'static [KeyEntry<P>],
}

impl<P> KeyTable<P> {
    pub(crate) fn keys(&self, page: &P, app: &App) -> Vec<KeyItem> {
        let mut keys = Vec::new();
        for entry in self.table {
            if (entry.when)(page, app) {
                keys.push(KeyItem::of(self.class, entry.binding));
            }
        }
        keys
    }

    pub(crate) fn action_for(&self, item: &KeyItem) -> Option<KeyAction<P>> {
        let entry = self.table.iter().find(|entry| item.is(entry.binding))?;
        Some(entry.action)
    }
}

/// The key tables of a mode that uses several classes. The legend lists them in this order.
pub(crate) struct KeyTableGroup<P: 'static>(pub(crate) &'static [&'static KeyTable<P>]);

impl<P> KeyTableGroup<P> {
    pub(crate) fn keys(&self, page: &P, app: &App) -> Vec<KeyItem> {
        let mut keys = Vec::new();
        for group in self.0 {
            keys.extend(group.keys(page, app));
        }
        keys
    }

    pub(crate) fn action_for(&self, item: &KeyItem) -> Option<KeyAction<P>> {
        self.0.iter().find_map(|group| group.action_for(item))
    }
}
