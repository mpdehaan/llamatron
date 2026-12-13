// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The objects an object holds, in the file's order, each by the name a page shows it by, such as a kit's voices; and
//! what a holder lets a list of its items do.

use crate::editing::value_error::ValueError;

/// What a list can do to its items.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ListActionKind {
    Add,
    Rename,
    Copy,
    Move,
    Sort,
    Delete,
}

/// One thing a holder lets a list of its items do, and why the holder refuses it, given the item it is done to.
pub struct ListAction<H: ?Sized> {
    pub kind: ListActionKind,
    pub refused: fn(&H, Option<&str>) -> Option<ValueError>,
}

impl<H: ?Sized> ListAction<H> {
    /// An action the holder never refuses.
    pub const fn allowed(kind: ListActionKind) -> ListAction<H> {
        ListAction { kind, refused: |_, _| None }
    }
}

/// An action asked of a holder's list, with what it acts on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ListActionRequest<'a> {
    Rename {
        name: &'a str,
        new: &'a str,
    },
    Copy {
        name: &'a str,
        new: &'a str,
    },
    /// Carries the item at a place of the list by an offset.
    Move {
        place: usize,
        offset: i64,
    },
    Sort,
    Delete {
        name: &'a str,
    },
}

impl ListActionRequest<'_> {
    pub fn kind(&self) -> ListActionKind {
        match self {
            ListActionRequest::Rename { .. } => ListActionKind::Rename,
            ListActionRequest::Copy { .. } => ListActionKind::Copy,
            ListActionRequest::Move { .. } => ListActionKind::Move,
            ListActionRequest::Sort => ListActionKind::Sort,
            ListActionRequest::Delete { .. } => ListActionKind::Delete,
        }
    }

    /// The name of the item acted on; none for an action on the whole list or on a place.
    pub fn name(&self) -> Option<&str> {
        match self {
            ListActionRequest::Rename { name, .. }
            | ListActionRequest::Copy { name, .. }
            | ListActionRequest::Delete { name } => Some(name),
            ListActionRequest::Move { .. } | ListActionRequest::Sort => None,
        }
    }
}

/// Moves the item at a place of a list up or down it by an offset, as Move mode carries it; false where it would pass
/// either end.
pub fn move_in_list<T>(items: &mut Vec<T>, place: usize, offset: i64) -> bool {
    let target = place as i64 + offset;
    if place >= items.len() || !(0..items.len() as i64).contains(&target) {
        return false;
    }
    let item = items.remove(place);
    items.insert(target as usize, item);
    true
}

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

    #[test]
    fn an_item_moves_by_its_offset_and_stops_at_either_end() {
        let mut names = NAMES.to_vec();
        assert!(move_in_list(&mut names, 0, 1));
        assert_eq!(names, [SECOND, FIRST]);
        assert!(!move_in_list(&mut names, 1, 1));
        assert!(!move_in_list(&mut names, 0, -1));
        assert!(!move_in_list(&mut names, PAST_THE_LAST, -1));
        assert_eq!(names, [SECOND, FIRST]);
    }
}
