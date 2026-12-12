// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The keys list `F1` and the top bar's Keys button open: every key that acts where the person is, from the one table
//! of actions, each its keys as the tracker shows them beside its action's title.

use llamatron_strings::text::window::ActionTitle;

use crate::actions::{taking_keys, ActionId, ActionStanding};
use crate::description::button_bar::BarButton;
use crate::description::list::ListDescription;
use crate::description::page::PageDescription;
use crate::description::subwindow::SubwindowDescription;
use crate::window::UxWindow;

/// The first of the keys list's targets, past every sample's.
const FIRST_TARGET: u32 = 7000;

/// The keys list for where the person is: the keys of the page, its tab, view or area first, then the keys that act
/// everywhere, as the tracker's F1 lists them; Back's button (ESC) in its corner closes it.
pub fn keys_list(window: &UxWindow) -> SubwindowDescription {
    let rows = taking_keys(window)
        .filter_map(|action| Some(vec![action.shown_keys()?, action.title.to_string()]));
    let list = ListDescription::of_rows(rows.collect(), FIRST_TARGET);
    SubwindowDescription::Open {
        title: ActionTitle::KEYS_LIST.to_string(),
        close: BarButton::of(ActionId::Back, ActionStanding::Applies),
        look: Box::new(PageDescription::List(list)),
    }
}
