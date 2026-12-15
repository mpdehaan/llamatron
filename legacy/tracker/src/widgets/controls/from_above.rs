// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Shows a value that a field takes from somewhere else, such as A Minor (from scene).

use llamatron_core::editing::inherited::InheritedFrom;

use crate::prelude::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct InheritedLabel<'a> {
    pub(crate) value: &'a str,
    pub(crate) above: InheritedFrom,
}

impl InheritedLabel<'_> {
    pub(crate) fn shown(&self) -> String {
        named(self.above.template(), &[(fill::VALUE, self.value.into())])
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
