// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A bar of buttons, each an action of the table: the top bar's, a page's, the sidebar's foot.

use llamatron_core::editing::icon::Icon;
use llamatron_model::commands::command::Command;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::actions::bars::UiBarGroups;
use crate::actions::{find, standing, UiActionStanding};
use crate::window::UiWindow;

/// One button: the command it gives, its icon where it has one, its title, what it says under the pointer, whether it
/// applies, is lit or is greyed, and whether it begins a group set apart from the buttons before it.
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct UiBarButton {
    pub action: Command,
    pub icon: Option<Icon>,
    pub title: String,
    pub hint: String,
    pub standing: UiActionStanding,
    pub starts_group: bool,
}

/// The buttons of some bars where the person is, in each bar's order: a button for each action not absent, the first
/// of each group after a bar's first beginning a group.
pub fn bar_buttons(window: &UiWindow, bars: &[UiBarGroups]) -> Vec<UiBarButton> {
    let mut buttons = Vec::new();
    for bar in bars {
        for (at, group) in bar.iter().enumerate() {
            let shown = group.iter().filter_map(|id| action_button(window, *id));
            for (place, mut button) in shown.enumerate() {
                button.starts_group = at > 0 && place == 0;
                buttons.push(button);
            }
        }
    }
    buttons
}

/// An action's button where the person is, beginning no group; none where the action is absent.
pub fn action_button(window: &UiWindow, id: Command) -> Option<UiBarButton> {
    let standing = standing(window, id);
    (standing != UiActionStanding::Absent).then(|| UiBarButton::of(id, standing)).flatten()
}

impl UiBarButton {
    /// An action's button standing as given, beginning no group; none for an action the table does not hold.
    pub fn of(id: Command, standing: UiActionStanding) -> Option<UiBarButton> {
        let action = find(id)?.1;
        Some(UiBarButton {
            action: id,
            icon: id.definition().and_then(|definition| definition.icon),
            title: action.title().to_string(),
            hint: action.hint(),
            standing,
            starts_group: false,
        })
    }
}
