// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The keys a field offers while the cursor is on it, for the legend and F1: a row's keys, which move along it or step
//! it, and the keys of the value under the cursor, the row's own or one of its cells'.

use crate::fields::field::Field;
use crate::fields::question::KeyOutcome;
use crate::keybindings::{Binding, KeyClass};
use crate::keys::shown::KeyItem;

/// A page's own keys that step the cell of a slot under the cursor, less then more.
pub(crate) type SlotKeys = (&'static Binding, &'static Binding);

/// Where a field's keys are offered: the class of keys of the page that holds it, the cell of the row the cursor is on,
/// the page's own keys that step a cell, less then more, where it has them, and whether the section a heading opens is
/// open.
#[derive(Clone, Copy)]
pub(crate) struct KeysAt {
    pub(crate) class: &'static KeyClass,
    pub(crate) cell: usize,
    pub(crate) slot_keys: Option<SlotKeys>,
    pub(crate) open: bool,
}

impl KeysAt {
    /// A key of the page's class of keys, by its binding.
    pub(crate) fn bind(&self, binding: &'static Binding) -> KeyItem {
        KeyItem::of(self.class, binding)
    }
}

impl Field {
    /// The keys the row offers: Left and Right along a row of tabs or of cells, and `[` and `]` where the row, or its
    /// cell under the cursor, steps.
    pub(crate) fn row_keys(&self, at: &KeysAt) -> Vec<KeyItem> {
        self.control.row_keys(self, at)
    }

    /// The keys of the value under the cursor: a heading opens or closes its section, ENTER, or Space too, does what
    /// the field says it does, and Bksp gives back what the field says it gives back.
    pub(crate) fn value_keys(&self, at: &KeysAt) -> Vec<KeyItem> {
        self.control.value_keys(self, at)
    }

    /// What a key makes of the field, as its control says: none where the key is none of the field's.
    pub(crate) fn key_outcome(
        &self,
        item: &KeyItem,
        slot_keys: Option<SlotKeys>,
    ) -> Option<KeyOutcome> {
        self.control.key_outcome(self, item, slot_keys)
    }

    /// What a key makes of the field's value: a step by the page's own keys for a slot, or what the keys of a value
    /// make.
    pub(crate) fn value_key_outcome(
        &self,
        item: &KeyItem,
        slot_keys: Option<SlotKeys>,
    ) -> Option<KeyOutcome> {
        let step_up = 1;
        let step_down = -1;
        if let Some((less, more)) = slot_keys {
            if item.is(more) {
                return Some(KeyOutcome::Edit(self.step_edit(step_up)));
            }
            if item.is(less) {
                return Some(KeyOutcome::Edit(self.step_edit(step_down)));
            }
        }
        self.press_outcome(item)
    }
}
