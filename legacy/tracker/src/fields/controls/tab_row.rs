// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The row of tabs, which the cursor can stop on.

use crate::fields::controls::FieldControl;
use crate::fields::field::{Field, KeyContext};
use crate::keybindings::FieldPage as Keys;
use crate::keys::shown::KeyItem;

#[derive(Clone, Debug)]
pub(crate) struct TabRowControl;

impl FieldControl for TabRowControl {
    fn cloned(&self) -> Box<dyn FieldControl> {
        Box::new(self.clone())
    }

    fn row_keys(&self, _row: &Field, at: &KeyContext) -> Vec<KeyItem> {
        vec![at.bind(&Keys::ALONG_TABS)]
    }
}
