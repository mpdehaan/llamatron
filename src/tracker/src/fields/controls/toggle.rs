// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A field that is on or off.

use llamatron_strings::legends;

use crate::fields::controls::FieldControl;
use crate::fields::field::{Edit, EnterAction, Field, KeyContext};
use crate::fields::question::KeyOutcome;
use crate::keybindings::FieldPage as Keys;
use crate::keys::shown::KeyItem;
use crate::prelude::*;
use crate::widgets::controls::label::Label;
use crate::widgets::controls::toggle_mark::toggle_mark;
use crate::widgets::geometry::Size;
use crate::widgets::map::Map;
use crate::widgets::Widget;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct ToggleControl {
    pub(crate) on: bool,
}

impl ToggleControl {
    pub(crate) fn shown(&self) -> &'static str {
        toggle_mark(self.on)
    }

    pub(crate) fn toggled(&self) -> Edit {
        Edit::Toggle(!self.on)
    }
}

impl Widget for ToggleControl {
    fn measure(&self, width: usize) -> Size {
        Label::value(self.shown()).measure(width)
    }

    fn draw(&self, width: usize, map: &mut Map) -> Vec<Text> {
        Label::value(self.shown()).draw(width, map)
    }
}

impl FieldControl for ToggleControl {
    fn cloned(&self) -> Box<dyn FieldControl> {
        Box::new(*self)
    }

    fn enter(&self) -> Option<EnterAction> {
        EnterAction::with_legend(legends::LegendWord::TOGGLE)
    }

    fn enter_key(&self, _what: &str, at: &KeyContext) -> KeyItem {
        at.bind(&Keys::TOGGLE)
    }

    fn enter_outcome(&self, _row: &Field) -> KeyOutcome {
        KeyOutcome::Edit(ToggleControl::toggled(self))
    }

    fn press_edit(&self) -> Option<Edit> {
        Some(Edit::Toggle(!self.on))
    }
}

#[cfg(test)]
mod tests {

    use super::*;

    #[test]
    fn a_toggle_shows_its_mark_and_enter_turns_it_over() {
        let on = ToggleControl { on: true };
        let off = ToggleControl { on: false };
        assert_eq!(on.shown(), marks::MSG_TOGGLE_ON);
        assert_eq!(off.shown(), marks::MSG_FIELD_TOGGLE_OFF);
        assert_eq!(on.toggled(), Edit::Toggle(false));
        assert_eq!(off.toggled(), Edit::Toggle(true));
    }
}
