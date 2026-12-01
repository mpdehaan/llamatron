// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A setting's row: its label and its value on one line, the cursor's mark before it.

use llamatron_strings::legends;

use crate::fields::drawing::{FieldPlace, Looks, RowLook};
use crate::fields::field::Field;
use crate::ui::text::Text;
use crate::widgets::controls::setting::{Settable, SettingLine};

#[derive(Debug)]
pub(crate) struct SettingLook;

impl RowLook for SettingLook {
    fn lines(&self, row: &Field, _looks: &Looks<'_>, place: FieldPlace) -> Vec<Text> {
        let open = false;
        let setting = SettingLine {
            label: row.drawn_label(open),
            label_width: place.label_width,
            value: row.value().to_string(),
            here: place.here,
            chooses: row.enter_what == legends::What::CHOOSE,
            settable: Settable::Yes,
        };
        vec![setting.line()]
    }
}
