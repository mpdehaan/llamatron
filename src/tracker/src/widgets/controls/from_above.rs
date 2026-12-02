// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A value from above: what a field takes where it sets nothing itself, shown with where it comes from, such as
//! `A Minor (from scene)` or `With Scene (from set)`, so that a person sees both the value that plays and its source.

use llamatron_names::fill;
use llamatron_strings::{marks, named};

use crate::screen::text::Text;
use crate::widgets::controls::label::Label;
use crate::widgets::geometry::Size;
use crate::widgets::map::Map;
use crate::widgets::Widget;

/// Where a value a field does not set comes from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Above {
    Pattern,
    Instrument,
    Scene,
    Song,
    Set,
}

impl Above {
    /// How a value from here is shown.
    fn template(self) -> &'static str {
        match self {
            Above::Pattern => marks::MSG_FROM_PATTERN_SHOWN,
            Above::Instrument => marks::MSG_FROM_INSTRUMENT_SHOWN,
            Above::Scene => marks::MSG_FROM_SCENE_SHOWN,
            Above::Song => marks::MSG_FROM_SONG_VALUE_SHOWN,
            Above::Set => marks::MSG_FROM_SET_SHOWN,
        }
    }
}

/// A value taken from above, as shown, and where it comes from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FromAbove<'a> {
    pub value: &'a str,
    pub above: Above,
}

impl FromAbove<'_> {
    /// The value with where it comes from.
    pub fn shown(&self) -> String {
        named(self.above.template(), &[(fill::VALUE, self.value.into())])
    }
}

impl Widget for FromAbove<'_> {
    fn measure(&self, width: usize) -> Size {
        Label::value(&self.shown()).measure(width)
    }

    fn draw(&self, width: usize, map: &mut Map) -> Vec<Text> {
        Label::value(&self.shown()).draw(width, map)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_value_from_above_says_where_it_comes_from() {
        let value = "A Minor";
        let from_scene = FromAbove {
            value,
            above: Above::Scene,
        }
        .shown();
        let from_song = FromAbove {
            value,
            above: Above::Song,
        }
        .shown();
        assert!(from_scene.starts_with(value));
        assert!(from_song.starts_with(value));
        assert_ne!(from_scene, from_song);
    }
}
