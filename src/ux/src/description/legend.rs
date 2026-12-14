// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The key legend at the foot of the glass, as the tracker's legend at the foot of its pages: every key that acts
//! where the person is, from the one table of actions.

use serde::Serialize;
use ts_rs::TS;

use crate::actions::{find, taking_keys_from, UiActionScope, UiUserAction};
use crate::window::arrange_clipboard::UiEdit;
use crate::window::UiWindow;

/// The lines the legend has on every page, so that every key that acts there shows, the window's beside the page's:
/// four at most (the user, 2026-12-12); a page has them whatever its keys, so that its height never changes. Hidden,
/// the legend has none, giving its room to the page (the user, 2026-12-14).
pub const LEGEND_LINES: u32 = 4;

/// Keys that act where the person is, in the table's order, and the lines the legend has.
#[derive(Serialize, TS, Clone, Debug, PartialEq)]
pub struct UiKeyLegend {
    pub keys: Vec<UiLegendKey>,
    pub lines: u32,
}

/// One action of the legend: its keys as the tracker shows them, and its title.
#[derive(Serialize, TS, Clone, Debug, PartialEq)]
pub struct UiLegendKey {
    pub keys: String,
    pub title: String,
}

impl UiKeyLegend {
    /// The legend at the glass's foot: every key that acts where the page's cursor is, the page's own first and then
    /// the window's, wherever the keys are (the user, 2026-12-13), then the Edit menu's Cut, Copy, Paste and Delete
    /// where they act on what the page's cursor is on; none while the legend is hidden, nor any lines.
    pub fn of(window: &UiWindow) -> UiKeyLegend {
        if !window.is_legend_shown() {
            return UiKeyLegend { keys: Vec::new(), lines: 0 };
        }
        let edits = UiEdit::ALL.into_iter().filter(|edit| window.edit_acts_on_page(*edit));
        let edits = edits.filter_map(|edit| find(edit.action()).map(|(_, action)| action));
        let mut shown: Vec<&UiUserAction> = Vec::new();
        for action in taking_keys_from(window, UiActionScope::Page).chain(edits) {
            if !shown.iter().any(|each| each.id == action.id) {
                shown.push(action);
            }
        }
        let keys = shown.into_iter().filter_map(|action| {
            Some(UiLegendKey { keys: action.shown_keys()?, title: action.title.to_string() })
        });
        UiKeyLegend { keys: keys.collect(), lines: LEGEND_LINES }
    }
}
