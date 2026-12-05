// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A setting that cannot take a value where it stands, such as Steps on a mixer, which hears no scale: its label and a
//! light `/`, which no key changes.

use super::{Control, DrawOptions, RowDrawing};
use crate::fields::field::Field;
use crate::screen::text::Text;
use crate::widgets::controls::setting::{Settable, SettingLine};

/// A setting shown with a light `/` in place of its value.
#[derive(Clone, Copy, Debug)]
pub(crate) struct BlockedControl;

impl Control for BlockedControl {
    fn cloned(&self) -> Box<dyn Control> {
        Box::new(*self)
    }

    fn lines(&self, row: &Field, _options: &DrawOptions<'_>, drawing: RowDrawing) -> Vec<Text> {
        let setting = SettingLine {
            label: row.display_label(),
            label_width: drawing.label_width,
            value: row.value().to_string(),
            has_cursor: drawing.is_selected,
            chooses: false,
            settable: Settable::Not,
        };
        vec![setting.line()]
    }
}
