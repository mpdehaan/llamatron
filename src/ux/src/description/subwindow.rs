// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A subwindow: a frame over the page, or a dropdown under the thing it opened from; one at a time.

use serde::Serialize;
use ts_rs::TS;

use crate::actions::{ActionId, ActionStanding};
use crate::description::button_bar::BarButton;
use crate::description::details::TabLabel;
use crate::description::list::ListDescription;
use crate::description::page::PageDescription;
use crate::window::targets::TargetId;

/// Whether a subwindow is open: a dialog with its title, the button in its corner that closes it, its tabs where it
/// has them, what it holds, in one of the looks, and the buttons under that, such as OK and Cancel; or a dropdown, a list standing just below (or,
/// with no room there, above) the thing it opened from, the page under it as it was.
#[derive(Serialize, TS, Clone, Debug, PartialEq)]
#[serde(tag = "state")]
pub enum SubwindowDescription {
    Closed,
    Open {
        title: String,
        close: Option<BarButton>,
        tabs: Vec<TabLabel>,
        look: Box<PageDescription>,
        buttons: Vec<BarButton>,
    },
    Dropdown {
        anchor: DropdownAnchor,
        list: ListDescription,
    },
}

impl SubwindowDescription {
    /// A dialog over the glass with its title, holding a look, Back's button (ESC) in its corner, and buttons under the
    /// look.
    pub fn dialog(
        title: &str,
        look: PageDescription,
        buttons: Vec<BarButton>,
    ) -> SubwindowDescription {
        SubwindowDescription::Open {
            title: title.to_string(),
            close: BarButton::of(ActionId::Back, ActionStanding::Applies),
            tabs: Vec::new(),
            look: Box::new(look),
            buttons,
        }
    }

    /// The dialog with a row of tabs over its look, such as Help's.
    pub fn with_tabs(self, tabs: Vec<TabLabel>) -> SubwindowDescription {
        match self {
            SubwindowDescription::Open { title, close, look, buttons, .. } => {
                SubwindowDescription::Open { title, close, tabs, look, buttons }
            }
            other => other,
        }
    }
}

/// The thing a dropdown opened from and stands under: one of the page's or the sidebar's, by its target; or one of the
/// top bar's buttons, by its action.
#[derive(Serialize, TS, Clone, Copy, Debug, PartialEq, Eq)]
pub enum DropdownAnchor {
    Target(TargetId),
    TopBarButton(ActionId),
}
