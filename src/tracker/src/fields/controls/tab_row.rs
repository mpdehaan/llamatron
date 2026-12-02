// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A tab box's row of tabs, which the cursor stops on.

use crate::fields::controls::Control;
use crate::fields::field::{Field, KeysAt};
use crate::keybindings::FieldPage as Keys;
use crate::keys::shown::KeyItem;

#[derive(Clone, Debug)]
pub(crate) struct TabRowControl;

impl Control for TabRowControl {
    fn cloned(&self) -> Box<dyn Control> {
        Box::new(self.clone())
    }

    fn row_keys(&self, _row: &Field, at: &KeysAt) -> Vec<KeyItem> {
        vec![at.bind(&Keys::ALONG_TABS)]
    }
}
