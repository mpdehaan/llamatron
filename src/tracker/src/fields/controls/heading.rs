// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A section's heading as a row's control: its open or closed mark and its name, marked where a value inside is set;
//! Space or ENTER opens or closes its section.

use crate::fields::controls::{clear_key, Control, DrawOptions, RowDrawing};
use crate::fields::field::{Field, KeysAt, SlotKeys};
use crate::fields::question::KeyOutcome;
use crate::keybindings::TreeView as TreeKeys;
use crate::keys::shown::KeyItem;
use crate::screen::text::Text;
use crate::widgets::controls::section_heading::{GapAbove, SectionHeading, StartsOpen};

impl Control for SectionHeading {
    fn cloned(&self) -> Box<dyn Control> {
        Box::new(self.clone())
    }

    fn lines(&self, row: &Field, looks: &DrawOptions<'_>, place: RowDrawing) -> Vec<Text> {
        let open = (looks.open)(row);
        vec![self.line(open, place.is_selected, place.label_width)]
    }

    fn allows_gap_below(&self) -> bool {
        false
    }

    /// The heading's name after the mark it starts with, which is as wide as the mark it has once opened or closed.
    fn label(&self, _row: &Field) -> String {
        self.drawn_label(self.starts_open == StartsOpen::Yes)
    }

    fn value_keys(&self, row: &Field, at: &KeysAt) -> Vec<KeyItem> {
        let opens = if at.open {
            &TreeKeys::CLOSE
        } else {
            &TreeKeys::OPEN
        };
        let mut keys = vec![KeyItem::of(&TreeKeys::CLASS, opens)];
        keys.extend(clear_key(row, at));
        keys
    }

    /// The key that opens or closes its section does so, and so does any key of a value.
    fn key_outcome(
        &self,
        row: &Field,
        item: &KeyItem,
        slot_keys: Option<SlotKeys>,
    ) -> Option<KeyOutcome> {
        if item.is(&TreeKeys::OPEN) || item.is(&TreeKeys::CLOSE) {
            return Some(KeyOutcome::Section);
        }
        let made = row.value_key_outcome(item, slot_keys);
        made.map(|_| KeyOutcome::Section)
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
