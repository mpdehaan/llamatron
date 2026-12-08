// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A list of items by name, as a set's sections, a song's tracks and a scene's clips hold them: copying one, moving one
//! up or down, and sorting them by name.

use crate::objects::naming::name_order;

/// Moves an item up or down its list, as Move mode carries it; false where it would pass either end.
pub(crate) fn move_named<T>(items: &mut Vec<(String, T)>, place: usize, offset: i64) -> bool {
    let target = place as i64 + offset;
    if place >= items.len() || target < 0 || target as usize >= items.len() {
        return false;
    }
    let item = items.remove(place);
    items.insert(target as usize, item);
    true
}

/// Adds a copy of an item at the end of its list under a new name, where the list holds the item.
pub(crate) fn copy_named<T: Clone>(items: &mut Vec<(String, T)>, name: &str, new: &str) {
    let Some(place) = items.iter().position(|(each, _)| each == name) else {
        return;
    };
    let copy = items[place].1.clone();
    items.push((new.to_string(), copy));
}

/// Sorts a list by name, ignoring capitals and reading a number a name ends in as a number.
pub(crate) fn sort_named<T>(items: &mut [(String, T)]) {
    items.sort_by_key(|(name, _)| name_order(name));
}
