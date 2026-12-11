// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A bar of buttons, each an action of the table: the top bar's, a page's, the sidebar's foot.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::actions::{ActionId, ActionPlace, ActionStanding, BarGroup, ButtonBar, UserAction};
use crate::window::UxWindow;

/// One button: the action it does, its title, what it says under the pointer, whether it applies, is lit or is
/// greyed, and whether it begins a group set apart from the buttons before it.
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct BarButton {
    pub action: ActionId,
    pub title: String,
    pub hint: String,
    pub standing: ActionStanding,
    pub starts_group: bool,
}

/// The buttons of some bars where the person is, in the table's order; an action no part of this page has none.
pub fn bar_buttons(window: &UxWindow, bars: &[ButtonBar]) -> Vec<BarButton> {
    let button = |action: &UserAction| {
        let ActionPlace::Bar(bar, group) = action.place else {
            return None;
        };
        let standing = action.standing(window);
        let is_shown = bars.contains(&bar) && standing != ActionStanding::Absent;
        is_shown.then(|| BarButton {
            action: action.id,
            title: action.title.to_string(),
            hint: action.hint(),
            standing,
            starts_group: group == BarGroup::Starts,
        })
    };
    UserAction::all().filter_map(button).collect()
}
