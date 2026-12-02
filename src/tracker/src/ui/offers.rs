// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A page's keys, each paired where it is declared with where it is offered and what it does, so that the keys a page
//! offers and the keys it answers are one list and cannot part: a key is offered exactly where it acts.

use crate::keybindings::{Binding, KeyClass};
use crate::keys::shown::KeyItem;
use crate::ui::app::App;

/// Whether a key is offered where the page's cursor is now.
pub(crate) type When<P> = fn(&P, &App) -> bool;

/// What a key does to the page and the set, handed its binding and the key pressed.
pub(crate) type Act<P> = fn(&mut P, &mut App, &KeyItem, &str);

/// One key of a page: its binding, where it is offered, and what it does.
pub(crate) struct Offer<P: 'static> {
    pub(crate) binding: &'static Binding,
    pub(crate) when: When<P>,
    pub(crate) act: Act<P>,
}

/// A key offered wherever its table is.
pub(crate) fn always<P>(_page: &P, _app: &App) -> bool {
    true
}

/// The keys of one of a page's modes, in its class.
pub(crate) struct Offers<P: 'static> {
    pub(crate) class: &'static KeyClass,
    pub(crate) table: &'static [Offer<P>],
}

impl<P> Offers<P> {
    /// The keys offered where the page's cursor is now.
    pub(crate) fn keys(&self, page: &P, app: &App) -> Vec<KeyItem> {
        let mut keys = Vec::new();
        for offer in self.table {
            if (offer.when)(page, app) {
                keys.push(KeyItem::of(self.class, offer.binding));
            }
        }
        keys
    }

    /// What a key of the table does, where the table holds it.
    pub(crate) fn act_of(&self, item: &KeyItem) -> Option<Act<P>> {
        let offer = self.table.iter().find(|offer| item.is(offer.binding))?;
        Some(offer.act)
    }
}

/// A mode whose keys come from several classes: its groups of keys, in the order the legend lists them, since the
/// legend puts a class's keys in its own order only within each run of them.
pub(crate) struct Mode<P: 'static>(pub(crate) &'static [&'static Offers<P>]);

impl<P> Mode<P> {
    /// The keys offered where the page's cursor is now, group by group.
    pub(crate) fn keys(&self, page: &P, app: &App) -> Vec<KeyItem> {
        let mut keys = Vec::new();
        for group in self.0 {
            keys.extend(group.keys(page, app));
        }
        keys
    }

    /// What a key of the mode does, where one of its groups holds it.
    pub(crate) fn act_of(&self, item: &KeyItem) -> Option<Act<P>> {
        self.0.iter().find_map(|group| group.act_of(item))
    }
}
