// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The objects an object holds, in the file's order, each by the name a page shows it by, such as a kit's voices.

/// The objects an object holds, under the heading a page shows over them.
#[derive(Clone, Debug, PartialEq)]
pub struct ObjectList<O> {
    pub heading: Option<&'static str>,
    pub items: Vec<NamedObject<O>>,
}

/// One object of a listing, by its name.
#[derive(Clone, Debug, PartialEq)]
pub struct NamedObject<O> {
    pub name: String,
    pub object: O,
}

impl<O> ObjectList<O> {
    /// The item of a number, counting from 1; none past the last.
    pub fn item(&self, number: usize) -> Option<&NamedObject<O>> {
        self.items.get(number.checked_sub(1)?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The made-up names of a listing's two items.
    mod test_names {
        pub(super) const FIRST: &str = "kick";
        pub(super) const SECOND: &str = "snare";
    }
    use test_names::{FIRST, SECOND};

    /// The names of a listing of two, and the number past its last.
    const NAMES: [&str; 2] = [FIRST, SECOND];
    const PAST_THE_LAST: usize = NAMES.len() + 1;

    #[test]
    fn an_item_is_found_by_its_number_from_one_and_none_past_the_last() {
        let named = |name: &&str| NamedObject { name: name.to_string(), object: () };
        let listing = ObjectList { heading: None, items: NAMES.iter().map(named).collect() };
        for (place, name) in NAMES.iter().enumerate() {
            assert_eq!(listing.item(place + 1).map(|item| item.name.as_str()), Some(*name));
        }
        assert!(listing.item(0).is_none());
        assert!(listing.item(PAST_THE_LAST).is_none());
    }
}
