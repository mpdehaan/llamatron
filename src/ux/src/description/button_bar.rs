// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A bar of buttons, each an action of the table: the top bar's, a page's, the sidebar's foot.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::actions::bars::BarGroups;
use crate::actions::{find, standing, ActionId, ActionStanding};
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

/// The buttons of some bars where the person is, in each bar's order: a button for each action not absent, the first
/// of each group after a bar's first beginning a group.
pub fn bar_buttons(window: &UxWindow, bars: &[BarGroups]) -> Vec<BarButton> {
    let mut buttons = Vec::new();
    for bar in bars {
        for (at, group) in bar.iter().enumerate() {
            let shown = group.iter().filter_map(|id| Some((find(*id)?.1, standing(window, *id))));
            let shown = shown.filter(|(_, standing)| *standing != ActionStanding::Absent);
            for (place, (action, standing)) in shown.enumerate() {
                buttons.push(BarButton {
                    action: action.id,
                    title: action.title.to_string(),
                    hint: action.hint(),
                    standing,
                    starts_group: at > 0 && place == 0,
                });
            }
        }
    }
    buttons
}
