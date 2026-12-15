// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The keys that a field uses, for the legend and F1.

use crate::fields::field::Field;
use crate::fields::question::KeyOutcome;
use crate::keybindings::{Binding, KeyClass};
use crate::keys::shown::KeyItem;

pub(crate) type SlotKeys = (&'static Binding, &'static Binding);

#[derive(Clone, Copy)]
pub(crate) struct KeyContext {
    pub(crate) class: &'static KeyClass,
    pub(crate) cell: usize,
    pub(crate) slot_keys: Option<SlotKeys>,
    pub(crate) open: bool,
}

impl KeyContext {
    pub(crate) fn bind(&self, binding: &'static Binding) -> KeyItem {
        KeyItem::of(self.class, binding)
    }
}

impl Field {
    pub(crate) fn row_keys(&self, context: &KeyContext) -> Vec<KeyItem> {
        self.control.row_keys(self, context)
    }

    pub(crate) fn value_keys(&self, context: &KeyContext) -> Vec<KeyItem> {
        self.control.value_keys(self, context)
    }

    pub(crate) fn key_outcome(
        &self,
        item: &KeyItem,
        slot_keys: Option<SlotKeys>,
    ) -> Option<KeyOutcome> {
        self.control.key_outcome(self, item, slot_keys)
    }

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
