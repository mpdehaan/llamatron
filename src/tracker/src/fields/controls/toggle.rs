// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A toggle as a row's control: Space or ENTER turns it the other way.

use crate::fields::controls::Control;
use crate::fields::field::{Edit, Field, KeysAt};
use crate::fields::question::Made;
use crate::keybindings::FieldPage as Keys;
use crate::ui::keys::KeyItem;
use crate::widgets::controls::toggle::Toggle;

impl Control for Toggle {
    fn cloned(&self) -> Box<dyn Control> {
        Box::new(*self)
    }

    fn turns_over(&self) -> bool {
        true
    }

    fn enter_key(&self, _row: &Field, at: &KeysAt) -> KeyItem {
        at.bind(&Keys::TOGGLE)
    }

    fn entered(&self, _row: &Field) -> Made {
        Made::Edit(Toggle::entered(self))
    }

    fn pressed(&self) -> Option<Edit> {
        Some(Edit::Toggle(!self.on))
    }
}
