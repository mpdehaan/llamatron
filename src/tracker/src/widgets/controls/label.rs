// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A line of text, styled by its role.

use llamatron_session::drawing::map::Map;
use llamatron_session::drawing::theme::{style_of, TextRole};

use crate::prelude::*;
use crate::widgets::Widget;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Label {
    pub(crate) text: String,
    pub(crate) role: TextRole,
}

impl Label {
    pub(crate) fn value(text: &str) -> Label {
        Label { text: text.to_string(), role: TextRole::Value }
    }

    pub(crate) fn line(&self) -> Text {
        Text::styled(&self.text, style_of(self.role))
    }
}

impl Widget for Label {
    fn draw(&self, _width: usize, _map: &mut Map) -> Vec<Text> {
        vec![self.line()]
    }
}

#[cfg(test)]
mod tests {
    use llamatron_session::drawing::text::cell_width;

    use super::*;

    #[test]
    fn a_label_is_one_line_as_wide_as_its_text_in_its_role() {
        let text = "▣ Synth: Pocket";
        let label = Label { text: text.to_string(), role: TextRole::Remark };
        assert_eq!(label.line().cell_len(), cell_width(text));
        assert_eq!(label.line().text(), text);
        assert_ne!(label.line().segments(), Label::value(text).line().segments());
    }
}
