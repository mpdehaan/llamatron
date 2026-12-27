// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The sorting of a list of items by name, such as a section of a set.

use crate::objects::naming::name_order;

/// Sorts a list by name, ignoring capitals and reading a number a name ends in as a number.
pub(crate) fn sort_named<T>(items: &mut [(String, T)]) {
    items.sort_by_key(|(name, _)| name_order(name));
}
