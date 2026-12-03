// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A line of text, styled by its role.

use crate::screen::text::Text;
use crate::widgets::geometry::Size;
use crate::widgets::map::Map;
use crate::widgets::theme::{style_of, Role};
use crate::widgets::Widget;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Label {
    pub text: String,
    pub role: Role,
}

impl Label {
    pub fn value(text: &str) -> Label {
        Label {
            text: text.to_string(),
            role: Role::Value,
        }
    }

    pub fn line(&self) -> Text {
        Text::styled(&self.text, style_of(self.role))
    }
}

impl Widget for Label {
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
    use crate::screen::text::cell_width;

    #[test]
    fn a_label_is_one_line_as_wide_as_its_text_in_its_role() {
        let text = "▣ Synth: Pocket";
        let label = Label {
            text: text.to_string(),
            role: Role::Remark,
        };
        let size = label.measure(0);
        assert_eq!(size.width, cell_width(text));
        assert_eq!(size.height, 1);
        assert_eq!(label.line().text(), text);
        assert_ne!(
            label.line().segments(),
            Label::value(text).line().segments()
        );
    }
}
