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
/// has them, what it holds, in one of the looks, the looks of its other tabs, drawn unseen under it so that the dialog
/// keeps the size of its largest tab, a box to type into where it asks for a text, such as Save As's file name, and the
/// buttons under that, such as OK and Cancel, with the one the keys' cursor is on where it has one; or a dropdown, a list
/// standing just below (or, with no room there, above) the thing it opened from, the page under it as it was, with the
/// action that closes it once the pointer leaves it and that thing, where leaving closes it.
#[derive(Serialize, TS, Clone, Debug, PartialEq)]
#[serde(tag = "state")]
pub enum SubwindowDescription {
    Closed,
    Open {
        title: String,
        close: Option<BarButton>,
        tabs: Vec<TabLabel>,
        look: Box<PageDescription>,
        unseen_tabs: Vec<PageDescription>,
        text_box: Option<TextBox>,
        buttons: Vec<BarButton>,
        button_cursor: Option<ActionId>,
    },
    Dropdown {
        anchor: DropdownAnchor,
        list: ListDescription,
        leaving_closes: Option<ActionId>,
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
            unseen_tabs: Vec::new(),
            text_box: None,
            buttons,
            button_cursor: None,
        }
    }

    /// The dialog with a row of tabs over its look, such as Help's, and the looks of the tabs not shown.
    pub fn with_tabs(
        mut self,
        tabs: Vec<TabLabel>,
        unseen_tabs: Vec<PageDescription>,
    ) -> SubwindowDescription {
        if let SubwindowDescription::Open { tabs: shown, unseen_tabs: unseen, .. } = &mut self {
            *shown = tabs;
            *unseen = unseen_tabs;
        }
        self
    }

    /// The dialog asking to confirm: the keys' cursor on one of its buttons, and a box to type into where it asks for
    /// a text.
    pub fn asking(mut self, cursor: ActionId, text_box: Option<TextBox>) -> SubwindowDescription {
        if let SubwindowDescription::Open { button_cursor, text_box: shown_box, .. } = &mut self {
            *button_cursor = Some(cursor);
            *shown_box = text_box;
        }
        self
    }

    /// A dropdown under the thing it opened from; one under a top bar's control closes, as ESC does, once the pointer
    /// leaves it and that control (the user, 2026-12-12).
    pub fn dropdown(anchor: DropdownAnchor, list: ListDescription) -> SubwindowDescription {
        let leaving_closes =
            matches!(anchor, DropdownAnchor::TopBarButton(_)).then_some(ActionId::Back);
        SubwindowDescription::Dropdown { anchor, list, leaving_closes }
    }
}

/// The thing a dropdown opened from and stands under: one of the page's or the sidebar's, by its target; or one of the
/// top bar's buttons, by its action.
/// A box in a dialog to type a text into: its target, which the text typed names, and its text now.
#[derive(Serialize, TS, Clone, Debug, PartialEq)]
pub struct TextBox {
    pub target: TargetId,
    pub text: String,
}

#[derive(Serialize, TS, Clone, Copy, Debug, PartialEq, Eq)]
pub enum DropdownAnchor {
    Target(TargetId),
    TopBarButton(ActionId),
}
