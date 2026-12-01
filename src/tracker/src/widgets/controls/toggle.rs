// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A toggle: a setting on or off, shown `▣` or `□`, which Space and ENTER turn over.

use llamatron_strings::marks;

use crate::fields::field::Edit;
use crate::ui::text::Text;
use crate::widgets::controls::label::Label;
use crate::widgets::geometry::Size;
use crate::widgets::map::Map;
use crate::widgets::Widget;

/// A setting on or off.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Toggle {
    pub on: bool,
}

impl Toggle {
    /// The mark the toggle shows.
    pub fn shown(&self) -> &'static str {
        if self.on {
            marks::MSG_TOGGLE_ON
        } else {
            marks::MSG_FIELD_TOGGLE_OFF
        }
    }

    /// What Space or ENTER makes of it: the other way.
    pub fn entered(&self) -> Edit {
        Edit::Toggle(!self.on)
    }
}

impl Widget for Toggle {
    fn measure(&self, width: usize) -> Size {
        Label::value(self.shown()).measure(width)
    }

    fn draw(&self, width: usize, map: &mut Map) -> Vec<Text> {
        Label::value(self.shown()).draw(width, map)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_toggle_shows_its_mark_and_enter_turns_it_over() {
        let on = Toggle { on: true };
        let off = Toggle { on: false };
        assert_eq!(on.shown(), marks::MSG_TOGGLE_ON);
        assert_eq!(off.shown(), marks::MSG_FIELD_TOGGLE_OFF);
        assert_eq!(on.entered(), Edit::Toggle(false));
        assert_eq!(off.entered(), Edit::Toggle(true));
    }
}
