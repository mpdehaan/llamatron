// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A subwindow: a frame over the page, or a dropdown under the thing it opened from; one at a time.

use serde::Serialize;
use ts_rs::TS;

use crate::actions::ActionId;
use crate::description::button_bar::BarButton;
use crate::description::list::ListDescription;
use crate::description::page::PageDescription;
use crate::window::targets::TargetId;

/// Whether a subwindow is open: a frame with its title, the button in its corner that closes it, and what it holds,
/// in one of the looks; or a dropdown, a list standing just below (or, with no room there, above) the thing it opened
/// from, the page under it as it was.
#[derive(Serialize, TS, Clone, Debug, PartialEq)]
#[serde(tag = "state")]
pub enum SubwindowDescription {
    Closed,
    Open { title: String, close: Option<BarButton>, look: Box<PageDescription> },
    Dropdown { anchor: DropdownAnchor, list: ListDescription },
}

/// The thing a dropdown opened from and stands under: one of the page's or the sidebar's, by its target; or one of the
/// top bar's buttons, by its action.
#[derive(Serialize, TS, Clone, Copy, Debug, PartialEq, Eq)]
pub enum DropdownAnchor {
    Target(TargetId),
    TopBarButton(ActionId),
}
