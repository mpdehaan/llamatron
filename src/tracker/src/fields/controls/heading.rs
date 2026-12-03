// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Makes a section's heading work as a row of a settings page.

use crate::fields::controls::{clear_key, Control, DrawOptions, RowDrawing};
use crate::fields::field::{Field, KeyContext, SlotKeys};
use crate::fields::question::KeyOutcome;
use crate::keybindings::TreeView as TreeKeys;
use crate::keys::shown::KeyItem;
use crate::screen::text::Text;
use crate::widgets::controls::section_heading::{GapAbove, SectionHeading, StartsOpen};

impl Control for SectionHeading {
    fn cloned(&self) -> Box<dyn Control> {
        Box::new(self.clone())
    }

    fn lines(&self, row: &Field, options: &DrawOptions<'_>, drawing: RowDrawing) -> Vec<Text> {
        let open = (options.open)(row);
        vec![self.line(open, drawing.is_selected, drawing.label_width)]
    }

    fn allows_gap_below(&self) -> bool {
        false
    }

    fn label(&self, _row: &Field) -> String {
        self.drawn_label(self.starts_open == StartsOpen::Yes)
    }

    fn value_keys(&self, row: &Field, at: &KeyContext) -> Vec<KeyItem> {
        let binding = if at.open {
            &TreeKeys::CLOSE
        } else {
            &TreeKeys::OPEN
        };
        let mut keys = vec![KeyItem::of(&TreeKeys::CLASS, binding)];
        keys.extend(clear_key(row, at));
        keys
    }

    fn key_outcome(
        &self,
        row: &Field,
        item: &KeyItem,
        slot_keys: Option<SlotKeys>,
    ) -> Option<KeyOutcome> {
        if item.is(&TreeKeys::OPEN) || item.is(&TreeKeys::CLOSE) {
            return Some(KeyOutcome::Section);
        }
        let outcome = row.value_key_outcome(item, slot_keys);
        outcome.map(|_| KeyOutcome::Section)
    }

    fn is_heading(&self) -> bool {
        true
    }

    fn space_toggles(&self) -> bool {
        true
    }

    fn is_open_by_default(&self) -> bool {
        self.starts_open == StartsOpen::Yes
    }

    fn has_gap_above(&self) -> bool {
        self.gap_above == GapAbove::EveryHeading
    }
}
