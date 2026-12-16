// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A tab's identity, declared once beside what owns the tab, by which every front end finds the tab, never by its words.

use llamatron_strings::{fill, named};

use crate::editing::icon::Icon;

/// A tab: its key, its label, the icon drawn before its label where it has one, and its place among the tabs of one
/// name, counted from 0, where a page shows several, such as a song's submixers, whose label carries the place's number
/// from 1.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct TabName {
    key: &'static str,
    label: &'static str,
    icon: Option<Icon>,
    place: Option<usize>,
}

impl TabName {
    pub const fn new(key: &'static str, label: &'static str) -> TabName {
        TabName { key, label, icon: None, place: None }
    }

    /// The tab, drawn with an icon before its label.
    pub const fn with_icon(self, icon: Icon) -> TabName {
        TabName { icon: Some(icon), ..self }
    }

    /// The icon drawn before its label, where it has one.
    pub fn icon(&self) -> Option<Icon> {
        self.icon
    }

    /// The tab of this name at a place among the tabs of the name.
    pub const fn at(self, place: usize) -> TabName {
        TabName { place: Some(place), ..self }
    }

    /// Whether it is a tab of a name, at any place.
    pub fn is_named(&self, name: TabName) -> bool {
        self.key == name.key
    }

    /// The label a front end shows, a place's number from 1 filled in where it has one.
    pub fn label(&self) -> String {
        match self.place {
            Some(place) => named(self.label, &[(fill::NUMBER, (place + 1).into())]),
            None => self.label.to_string(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The made-up tabs' names.
    mod test_names {
        pub(super) const NUMBERED_NAME: &str = "numbered";
        pub(super) const OTHER_NAME: &str = "other";
    }
    use test_names::{NUMBERED_NAME, OTHER_NAME};

    const NUMBERED: TabName = TabName::new(NUMBERED_NAME, "Mixer {number}");
    const OTHER: TabName = TabName::new(OTHER_NAME, "Master");

    /// A tab at a place shows the place's number from 1; a tab of no place shows its label as it is.
    #[test]
    fn a_tabs_label_carries_its_places_number_from_one() {
        let place = 2;
        assert_eq!(NUMBERED.at(place).label(), "Mixer 3");
        assert_eq!(OTHER.label(), "Master");
    }

    /// Tabs of one name at two places are two tabs, each of that name, and of no other.
    #[test]
    fn tabs_of_one_name_at_two_places_differ_but_share_the_name() {
        let (first, second) = (NUMBERED.at(0), NUMBERED.at(1));
        assert_ne!(first, second);
        assert!(first.is_named(NUMBERED) && second.is_named(NUMBERED));
        assert!(!first.is_named(OTHER));
    }
}
