// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A section's heading as a row's control: its open or closed mark and its name, marked where a value inside is set;
//! Space or ENTER opens or closes its section.

use crate::fields::controls::{clear_key, Control, FieldPlace, Looks};
use crate::fields::field::{Field, KeysAt};
use crate::keybindings::TreeView as TreeKeys;
use crate::ui::keys::KeyItem;
use crate::ui::text::Text;
use crate::widgets::controls::section_heading::{SectionHeading, StartsOpen};

impl Control for SectionHeading {
    fn cloned(&self) -> Box<dyn Control> {
        Box::new(self.clone())
    }

    fn lines(&self, row: &Field, looks: &Looks<'_>, place: FieldPlace) -> Vec<Text> {
        let open = (looks.open)(row);
        vec![self.line(open, place.here, place.label_width)]
    }

    fn may_leave_a_gap(&self) -> bool {
        false
    }

    fn label(&self, _row: &Field, open: bool) -> String {
        self.drawn_label(open)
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

    fn is_heading(&self) -> bool {
        true
    }

    fn turns_over(&self) -> bool {
        true
    }

    fn starts_open(&self) -> bool {
        self.starts_open == StartsOpen::Yes
    }
}
