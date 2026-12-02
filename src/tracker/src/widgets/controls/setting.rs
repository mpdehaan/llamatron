// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A setting's line, drawn the same on a settings page and in a dialog of fields: the cursor's mark, the label padded to
//! its column, bold under the cursor, and the value with a space either side, a dim mark after a value chosen from a
//! picker, the whole value dim where the setting cannot be set.

use llamatron_strings::marks;

use crate::screen::drawing::{cursor_text, padded};
use crate::screen::text::{self, Text};
use crate::widgets::geometry::Size;
use crate::widgets::map::Map;
use crate::widgets::theme::{style_of, Role};
use crate::widgets::Widget;

/// The gap after the widest label, before the values.
pub(crate) const LABEL_GAP: usize = 2;

/// Whether a setting can be set where it stands, or is shown dim, as a drum pattern's scale length is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Settable {
    Yes,
    Not,
}

/// One setting's line: its label, the width of its label column, its value as shown, whether the cursor is on it,
/// whether its ENTER opens a picker, and whether it can be set.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SettingLine {
    pub label: String,
    pub label_width: usize,
    pub value: String,
    pub here: bool,
    pub chooses: bool,
    pub settable: Settable,
}

impl SettingLine {
    /// The line drawn.
    pub fn line(&self) -> Text {
        let mut line = Text::default();
        line.append_text(&cursor_text(self.here));
        let label_role = if self.here { Role::Chosen } else { Role::Label };
        line.append(
            &text::padded(&self.label, self.label_width),
            style_of(label_role),
        );
        let value_role = match self.settable {
            Settable::Yes => Role::Value,
            Settable::Not => Role::Remark,
        };
        line.append(&padded(&self.value), style_of(value_role));
        if self.chooses {
            line.append(marks::MSG_PICKER_MARK, style_of(Role::Remark));
        }
        line
    }
}

impl Widget for SettingLine {
    fn measure(&self, _width: usize) -> Size {
        Size {
            width: self.line().cell_len(),
            height: 1,
        }
    }

    fn draw(&self, _width: usize, _map: &mut Map) -> Vec<Text> {
        vec![self.line()]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::screen::drawing::cursor_mark;
    use crate::screen::text::cell_width;

    #[test]
    fn a_setting_is_its_mark_its_label_in_its_column_and_its_value_spaced() {
        let label_width = 12;
        let label = "Steps";
        let value = "16";
        let setting = SettingLine {
            label: label.to_string(),
            label_width,
            value: value.to_string(),
            here: true,
            chooses: true,
            settable: Settable::Yes,
        };
        let line = setting.line();
        let here = true;
        let mark = cell_width(cursor_mark(here));
        assert_eq!(
            line.cell_len(),
            mark + label_width + cell_width(&padded(value)) + cell_width(marks::MSG_PICKER_MARK)
        );
        assert!(line.text().contains(&padded(value)));
        let dim = SettingLine {
            settable: Settable::Not,
            ..setting.clone()
        };
        assert_eq!(dim.line().text(), setting.line().text());
        assert_ne!(dim.line().segments(), setting.line().segments());
    }
}
