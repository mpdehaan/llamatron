// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The keys a field offers while the cursor is on it, for the legend and F1: a row's keys, which move along it or step
//! it, and the keys of the value under the cursor, the row's own or one of its cells'.

use llamatron_names::words;
use llamatron_strings::legends;

use crate::fields::field::Field;
use crate::fields::question::Made;
use crate::keybindings::{Binding, FieldPage as Keys, KeyClass, TreeView as TreeKeys};
use crate::ui::keys::KeyItem;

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
    fn bind(&self, binding: &'static Binding) -> KeyItem {
        KeyItem::of(self.class, binding)
    }
}

impl Field {
    /// The keys the row offers: Left and Right along a row of tabs or of cells, and `[` and `]` where the row, or its
    /// cell under the cursor, steps.
    pub(crate) fn row_keys(&self, at: &KeysAt) -> Vec<KeyItem> {
        if self.is_tab_row() {
            return vec![at.bind(&Keys::ALONG_TABS)];
        }
        if self.is_cells() {
            return self.cells_keys(at);
        }
        if self.adjusts {
            return vec![at.bind(&Keys::MORE), at.bind(&Keys::LESS)];
        }
        Vec::new()
    }

    /// The keys of a row of cells: Left and Right along it, and the keys that step the cell under the cursor, the page's
    /// own for a slot or `[` and `]` where it has none.
    fn cells_keys(&self, at: &KeysAt) -> Vec<KeyItem> {
        let mut keys = vec![at.bind(&Keys::ALONG_CELLS)];
        let last = self.cells.len().saturating_sub(1);
        let cell = self.cells.get(at.cell.min(last));
        if self.stepped_cells && cell.is_some_and(|cell| cell.adjusts) {
            let (less, more) = at.slot_keys.unwrap_or((&Keys::LESS, &Keys::MORE));
            keys.push(at.bind(more));
            keys.push(at.bind(less));
        }
        keys
    }

    /// The keys of the value under the cursor: a heading opens or closes its section, ENTER, or Space too, does what
    /// the field says it does, and Bksp gives back what the field says it gives back.
    pub(crate) fn value_keys(&self, at: &KeysAt) -> Vec<KeyItem> {
        let mut keys = Vec::new();
        if self.is_heading() {
            let opens = if at.open {
                &TreeKeys::CLOSE
            } else {
                &TreeKeys::OPEN
            };
            keys.push(KeyItem::of(&TreeKeys::CLASS, opens));
        } else if self.enters {
            keys.push(self.enter_key(at));
        }
        if self.clears {
            keys.push(at.bind(&Keys::CLEAR).saying(&self.clear_what));
        }
        keys
    }

    /// The key that enters the field: a toggle's, ENTER with Space where Space types too, or ENTER alone.
    fn enter_key(&self, at: &KeysAt) -> KeyItem {
        if self.is_toggle() {
            return at.bind(&Keys::TOGGLE);
        }
        let enter = at.bind(&Keys::ENTER).saying(&self.enter_what);
        if !self.types_with_space {
            return enter;
        }
        let space_too = enter.with_keys(vec![words::SPACE, words::ENTER]);
        space_too.named(legends::KeyName::SPACE_ENTER)
    }

    /// What a key makes of the field: a step by the page's own keys for a slot, or what the field's own keys make.
    pub(crate) fn made_of(&self, item: &KeyItem, slot_keys: Option<SlotKeys>) -> Option<Made> {
        let step_up = 1;
        let step_down = -1;
        if let Some((less, more)) = slot_keys {
            if item.is(more) {
                return Some(Made::Edit(self.adjusted(step_up)));
            }
            if item.is(less) {
                return Some(Made::Edit(self.adjusted(step_down)));
            }
        }
        self.pressed(item)
    }
}
