// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Shows a value that a field takes from somewhere else, such as A Minor (from scene).

use llamatron_core::editing::above::InheritedFrom;
use llamatron_strings::legends;

use crate::prelude::*;
use crate::widgets::controls::label::Label;
use crate::widgets::geometry::Size;
use crate::widgets::map::Map;
use crate::widgets::Widget;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Above {
    Pattern,
    Instrument,
    Scene,
    Song,
    Set,
    Subgenre,
    Arc,
    Energy,
    Type,
}

impl Above {
    fn template(self) -> &'static str {
        match self {
            Above::Arc => marks::MSG_FROM_ARC_SHOWN,
            Above::Energy => marks::MSG_FROM_ENERGY_SHOWN,
            Above::Type => marks::MSG_FROM_TYPE_SHOWN,
            Above::Pattern => marks::MSG_FROM_PATTERN_SHOWN,
            Above::Instrument => marks::MSG_FROM_INSTRUMENT_SHOWN,
            Above::Scene => marks::MSG_FROM_SCENE_SHOWN,
            Above::Song => marks::MSG_FROM_SONG_VALUE_SHOWN,
            Above::Set => marks::MSG_FROM_SET_SHOWN,
            Above::Subgenre => marks::MSG_FROM_SUBGENRE_SHOWN,
        }
    }

    /// What Bksp brings back, as its legend says: the value from this level.
    pub fn legend(self) -> &'static str {
        match self {
            Above::Arc => legends::MSG_FROM_ARC_WHAT,
            Above::Energy => legends::MSG_FROM_ENERGY_WHAT,
            Above::Type => legends::MSG_FROM_TYPE_WHAT,
            Above::Pattern => legends::MSG_FROM_PATTERN_WHAT,
            Above::Instrument => legends::MSG_FROM_INSTRUMENT_WHAT,
            Above::Scene => legends::MSG_FROM_SCENE_WHAT,
            Above::Song => legends::MSG_FROM_SONG_WHAT,
            Above::Set => legends::MSG_FROM_SET_WHAT,
            Above::Subgenre => legends::MSG_FROM_SUBGENRE_WHAT,
        }
    }
}

/// The mark a page shows for the object a setting left out takes its value from.
impl From<InheritedFrom> for Above {
    fn from(source: InheritedFrom) -> Above {
        match source {
            InheritedFrom::Pattern => Above::Pattern,
            InheritedFrom::Instrument => Above::Instrument,
            InheritedFrom::Scene => Above::Scene,
            InheritedFrom::Song => Above::Song,
            InheritedFrom::Set => Above::Set,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InheritedLabel<'a> {
    pub value: &'a str,
    pub above: Above,
}

impl InheritedLabel<'_> {
    pub fn shown(&self) -> String {
        named(self.above.template(), &[(fill::VALUE, self.value.into())])
    }
}

impl Widget for InheritedLabel<'_> {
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
        let from_scene = InheritedLabel { value, above: Above::Scene }.shown();
        let from_song = InheritedLabel { value, above: Above::Song }.shown();
        assert!(from_scene.starts_with(value));
        assert!(from_song.starts_with(value));
        assert_ne!(from_scene, from_song);
    }
}
