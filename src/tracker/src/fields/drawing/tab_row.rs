// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The row of tabs, where the cursor stops: drawn as a setting's row is, and known to its page as the tabs' row.

use crate::fields::drawing::setting::SettingLook;
use crate::fields::drawing::{FieldPlace, Looks, RowLook};
use crate::fields::field::Field;
use crate::ui::text::Text;

#[derive(Debug)]
pub(crate) struct TabRowLook;

impl RowLook for TabRowLook {
    fn lines(&self, row: &Field, looks: &Looks<'_>, place: FieldPlace) -> Vec<Text> {
        SettingLook.lines(row, looks, place)
    }

    fn is_tab_row(&self) -> bool {
        true
    }
}
