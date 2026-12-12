// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The keys list `F1` opens: every key that acts where the person is, each its keys as the tracker shows them beside its title.

use llamatron_strings::text::window::ActionTitle;

use crate::description::legend::KeyLegend;
use crate::description::list::ListDescription;
use crate::description::page::PageDescription;
use crate::description::subwindow::SubwindowDescription;
use crate::window::UxWindow;

/// The first of the keys list's targets, past every sample's.
const FIRST_TARGET: u32 = 7000;

/// The keys list for where the person is.
pub fn keys_list(window: &UxWindow) -> SubwindowDescription {
    let legend = KeyLegend::every_key(window);
    let rows = legend.keys.into_iter().map(|key| vec![key.keys, key.title]).collect();
    let list = ListDescription::of_rows(rows, FIRST_TARGET);
    SubwindowDescription::Open {
        title: ActionTitle::KEYS_LIST.to_string(),
        look: Box::new(PageDescription::List(list)),
    }
}
