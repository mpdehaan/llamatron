// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A field with a line of text.

use llamatron_strings::legends;

use crate::fields::controls::FieldControl;
use crate::fields::field::{Edit, EnterAction, Field};
use crate::fields::question::{KeyOutcome, Question};
use crate::prelude::*;
use crate::widgets::controls::label::Label;
use crate::widgets::geometry::Size;
use crate::widgets::map::Map;
use crate::widgets::Widget;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct TextControl {
    pub(crate) current: String,
    pub(crate) blank: String,
}

impl TextControl {
    pub(crate) fn shown(&self) -> &str {
        if self.current.is_empty() {
            marks::MSG_NONE_SHOWN
        } else {
            &self.current
        }
    }

    pub(crate) fn question(&self, title: &str) -> Question {
        Question::Text { title: title.to_string(), value: self.current.clone() }
    }

    pub(crate) fn clear(&self) -> Edit {
        Edit::Text(self.blank.clone())
    }
}

impl Widget for TextControl {
    fn measure(&self, width: usize) -> Size {
        Label::value(self.shown()).measure(width)
    }

    fn draw(&self, width: usize, map: &mut Map) -> Vec<Text> {
        Label::value(self.shown()).draw(width, map)
    }
}

impl FieldControl for TextControl {
    fn cloned(&self) -> Box<dyn FieldControl> {
        Box::new(self.clone())
    }

    fn enter(&self) -> Option<EnterAction> {
        EnterAction::with_legend(legends::LegendWord::EDIT)
    }

    fn enter_outcome(&self, row: &Field) -> KeyOutcome {
        KeyOutcome::OpenDialog(TextControl::question(self, &row.label))
    }

    fn clear_edit(&self) -> Edit {
        TextControl::clear(self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_blank_text_shows_none_and_bksp_blanks_it() {
        let typed = TextControl { current: "first verse".to_string(), blank: String::new() };
        assert_eq!(typed.shown(), typed.current);
        assert_eq!(typed.clear(), Edit::Text(String::new()));
        let blank = TextControl { current: String::new(), ..typed.clone() };
        assert_eq!(blank.shown(), marks::MSG_NONE_SHOWN);
        let title = "Title";
        assert_eq!(
            typed.question(title),
            Question::Text { title: title.to_string(), value: typed.current }
        );
    }
}
