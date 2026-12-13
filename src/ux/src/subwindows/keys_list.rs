// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The keys list, Help's Keyboard Navigation tab: every key that acts where the person is, from the one table of
//! actions, each its keys as the tracker shows them beside its action's title.

use crate::actions::taking_keys;
use crate::description::list::UiListDescription;
use crate::window::UiWindow;

/// The first of the keys list's targets, past every capture's.
const FIRST_TARGET: u32 = 7000;

/// The keys list for where the person is: the keys of the page, its tab, view or area first, then the keys that act
/// everywhere, as the tracker's F1 lists them.
pub fn keys_list(window: &UiWindow) -> UiListDescription {
    let rows = taking_keys(window)
        .filter_map(|action| Some(vec![action.shown_keys()?, action.title.to_string()]));
    UiListDescription::of_rows(rows.collect(), FIRST_TARGET)
}
