// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Draws the heading of a section that can be opened and closed.

use llamatron_names::fill;
use llamatron_strings::{labels, marks, named};

use crate::screen::drawing::{cursor_text, padded};
use crate::screen::text::{self, Text};
use crate::widgets::controls::label::Label;
use crate::widgets::geometry::Size;
use crate::widgets::map::Map;
use crate::widgets::theme::{style_of, Role};
use crate::widgets::Widget;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StartsOpen {
    Yes,
    No,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HasValue {
    Yes,
    No,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GapAbove {
    #[default]
    FirstHeading,
    EveryHeading,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SectionHeading {
    pub name: String,
    pub starts_open: StartsOpen,
    pub has_value: HasValue,
    pub note: Option<String>,
    pub gap_above: GapAbove,
}

impl SectionHeading {
    pub fn drawn_label(&self, open: bool) -> String {
        let mark = if open {
            marks::MSG_SECTION_OPEN_MARK
        } else {
            marks::MSG_SECTION_CLOSED_MARK
        };
        named(
            labels::MSG_SECTION_LABEL,
            &[
                (fill::MARK, mark.into()),
                (fill::NAME, self.name.as_str().into()),
            ],
        )
    }

    pub fn shown(&self) -> String {
        match (&self.note, self.has_value) {
            (Some(note), _) => note.clone(),
            (None, HasValue::Yes) => marks::MSG_SECTION_SET.to_string(),
            (None, HasValue::No) => String::new(),
        }
    }

    pub fn line(&self, open: bool, has_cursor: bool, label_width: usize) -> Text {
        let mut line = Text::default();
        line.append_text(&cursor_text(has_cursor));
        line.append(
            &text::padded(&self.drawn_label(open), label_width),
            style_of(Role::Heading),
        );
        line.append(&padded(&self.shown()), style_of(Role::Remark));
        line
    }

    fn label(&self) -> Label {
        Label {
            text: self.drawn_label(self.starts_open == StartsOpen::Yes),
            role: Role::Heading,
        }
    }
}

impl Widget for SectionHeading {
    fn measure(&self, width: usize) -> Size {
        self.label().measure(width)
    }

    fn draw(&self, width: usize, map: &mut Map) -> Vec<Text> {
        self.label().draw(width, map)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_heading_marks_open_or_closed_and_says_a_value_inside_is_set() {
        let name = "Advanced";
        let heading = SectionHeading {
            name: name.to_string(),
            starts_open: StartsOpen::No,
            has_value: HasValue::Yes,
            note: None,
            gap_above: GapAbove::default(),
        };
        let open = true;
        let closed = false;
        assert!(heading.drawn_label(open).contains(name));
        assert_ne!(heading.drawn_label(open), heading.drawn_label(closed));
        assert_eq!(heading.shown(), marks::MSG_SECTION_SET);
        let note = "3 lanes";
        let saying = SectionHeading {
            note: Some(note.to_string()),
            ..heading.clone()
        };
        assert_eq!(saying.shown(), note);
        let unset = SectionHeading {
            has_value: HasValue::No,
            ..heading
        };
        assert_eq!(unset.shown(), "");
    }
}
