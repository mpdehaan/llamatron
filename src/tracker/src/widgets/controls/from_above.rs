// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Shows a value that a field takes from somewhere else, such as A Minor (from scene).

use llamatron_core::editing::above::InheritedFrom;

use crate::prelude::*;
use crate::widgets::controls::label::Label;
use crate::widgets::geometry::Size;
use crate::widgets::map::Map;
use crate::widgets::Widget;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InheritedLabel<'a> {
    pub value: &'a str,
    pub above: InheritedFrom,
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
        let from_scene = InheritedLabel { value, above: InheritedFrom::Scene }.shown();
        let from_song = InheritedLabel { value, above: InheritedFrom::Song }.shown();
        assert!(from_scene.starts_with(value));
        assert!(from_song.starts_with(value));
        assert_ne!(from_scene, from_song);
    }
}
