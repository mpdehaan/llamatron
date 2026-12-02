// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A section's heading on a long page of rows: `+ Name` closed, `- Name` open, which Space and ENTER open and close,
//! saying `(set)` after it where a value inside is set, or what it says in that place.

use llamatron_names::fill;
use llamatron_strings::{labels, marks, named};

use crate::screen::drawing::{cursor_text, padded};
use crate::screen::text::{self, Text};
use crate::widgets::controls::label::Label;
use crate::widgets::geometry::Size;
use crate::widgets::map::Map;
use crate::widgets::theme::{style_of, Role};
use crate::widgets::Widget;

/// Whether a section starts open, before a person opens or closes it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StartsOpen {
    Yes,
    No,
}

/// Whether a value inside a section is set.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InsideSet {
    Yes,
    No,
}

/// Which of a page's headings have a blank line above them: the first alone, or every one, as headings that each
/// open onto a row of slots do.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GapAbove {
    #[default]
    FirstHeading,
    EveryHeading,
}

/// A section's heading: its name, whether it starts open, whether a value inside is set, what it says after its
/// name in place of the mark of a value set, and which of its page's headings have a blank line above them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SectionHeading {
    pub name: String,
    pub starts_open: StartsOpen,
    pub inside: InsideSet,
    pub said: Option<String>,
    pub gap_above: GapAbove,
}

impl SectionHeading {
    /// The heading's label, its open or closed mark before its name.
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

    /// What it says after its label: what it is given to say, the mark of a value set inside, or nothing.
    pub fn shown(&self) -> String {
        match (&self.said, self.inside) {
            (Some(said), _) => said.clone(),
            (None, InsideSet::Yes) => marks::MSG_SECTION_SET.to_string(),
            (None, InsideSet::No) => String::new(),
        }
    }

    /// The heading's line on a page of rows: the cursor's mark, its label, open or closed, bold in a column of a width,
    /// then what it says, dim.
    pub fn line(&self, open: bool, here: bool, label_width: usize) -> Text {
        let mut line = Text::default();
        line.append_text(&cursor_text(here));
        line.append(
            &text::padded(&self.drawn_label(open), label_width),
            style_of(Role::Heading),
        );
        line.append(&padded(&self.shown()), style_of(Role::Remark));
        line
    }

    /// The heading's label, closed as it starts or open, by its heading role.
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
            inside: InsideSet::Yes,
            said: None,
            gap_above: GapAbove::default(),
        };
        let open = true;
        let closed = false;
        assert!(heading.drawn_label(open).contains(name));
        assert_ne!(heading.drawn_label(open), heading.drawn_label(closed));
        assert_eq!(heading.shown(), marks::MSG_SECTION_SET);
        let said = "3 lanes";
        let saying = SectionHeading {
            said: Some(said.to_string()),
            ..heading.clone()
        };
        assert_eq!(saying.shown(), said);
        let unset = SectionHeading {
            inside: InsideSet::No,
            ..heading
        };
        assert_eq!(unset.shown(), "");
    }
}
