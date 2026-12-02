// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A toggle: a setting on or off, shown `▣` or `□`, which Space and ENTER turn over.

use llamatron_strings::legends;

use crate::fields::controls::Control;
use crate::fields::field::{Edit, Enter, Field, KeysAt};
use crate::fields::question::KeyOutcome;
use crate::keybindings::FieldPage as Keys;
use crate::keys::shown::KeyItem;
use crate::screen::text::Text;
use crate::widgets::controls::label::Label;
use crate::widgets::controls::toggle_mark::toggle_mark;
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
        toggle_mark(self.on)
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

impl Control for Toggle {
    fn cloned(&self) -> Box<dyn Control> {
        Box::new(*self)
    }

    fn space_toggles(&self) -> bool {
        true
    }

    fn enter(&self) -> Option<Enter> {
        Enter::with_legend(legends::What::TOGGLE)
    }

    fn enter_key(&self, _what: &str, at: &KeysAt) -> KeyItem {
        at.bind(&Keys::TOGGLE)
    }

    fn enter_outcome(&self, _row: &Field) -> KeyOutcome {
        KeyOutcome::Edit(Toggle::entered(self))
    }

    fn press_edit(&self) -> Option<Edit> {
        Some(Edit::Toggle(!self.on))
    }
}

#[cfg(test)]
mod tests {
    use llamatron_strings::marks;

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
