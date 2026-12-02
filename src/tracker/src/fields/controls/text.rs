// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A text field: a line of text typed with ENTER, shown as `(none)` while blank, which Bksp blanks.

use llamatron_strings::{legends, marks};

use crate::fields::controls::Control;
use crate::fields::field::{Edit, Enter, Field};
use crate::fields::question::{KeyOutcome, Question};
use crate::screen::text::Text;
use crate::widgets::controls::label::Label;
use crate::widgets::geometry::Size;
use crate::widgets::map::Map;
use crate::widgets::Widget;

/// A typed line: the text held, and what Bksp leaves it as.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TypedText {
    pub current: String,
    pub blank: String,
}

impl TypedText {
    /// The text shown: the text held, or `(none)` while it is blank.
    pub fn shown(&self) -> &str {
        if self.current.is_empty() {
            marks::MSG_NONE_SHOWN
        } else {
            &self.current
        }
    }

    /// What ENTER makes of it: a prompt of a title for the text typed, holding the text now.
    pub fn entered(&self, title: &str) -> Question {
        Question::Text {
            title: title.to_string(),
            value: self.current.clone(),
        }
    }

    /// What Bksp makes of it: its blank.
    pub fn cleared(&self) -> Edit {
        Edit::Text(self.blank.clone())
    }
}

impl Widget for TypedText {
    fn measure(&self, width: usize) -> Size {
        Label::value(self.shown()).measure(width)
    }

    fn draw(&self, width: usize, map: &mut Map) -> Vec<Text> {
        Label::value(self.shown()).draw(width, map)
    }
}

impl Control for TypedText {
    fn cloned(&self) -> Box<dyn Control> {
        Box::new(self.clone())
    }

    fn enter(&self) -> Option<Enter> {
        Enter::with_legend(legends::What::EDIT)
    }

    fn enter_outcome(&self, row: &Field) -> KeyOutcome {
        KeyOutcome::OpenDialog(TypedText::entered(self, &row.label))
    }

    fn clear_edit(&self) -> Edit {
        TypedText::cleared(self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_blank_text_shows_none_and_bksp_blanks_it() {
        let typed = TypedText {
            current: "first verse".to_string(),
            blank: String::new(),
        };
        assert_eq!(typed.shown(), typed.current);
        assert_eq!(typed.cleared(), Edit::Text(String::new()));
        let blank = TypedText {
            current: String::new(),
            ..typed.clone()
        };
        assert_eq!(blank.shown(), marks::MSG_NONE_SHOWN);
        let title = "Title";
        assert_eq!(
            typed.entered(title),
            Question::Text {
                title: title.to_string(),
                value: typed.current,
            }
        );
    }
}
