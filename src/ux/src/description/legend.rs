// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The key legend at the foot of the glass, as the tracker's legend at the foot of its pages: the page's own keys
//! where the person is, from the one table of actions.

use serde::Serialize;
use ts_rs::TS;

use crate::actions::{find, is_page_key, taking_keys_from, UiActionScope, UiUserAction};
use crate::keys::chords::UiKeyChord;
use crate::window::arrange_clipboard::UiEdit;
use crate::window::UiWindow;

/// The keys that act everywhere, which no legend shows.
const EVERYWHERE_KEYS: [UiKeyChord; 2] = [UiKeyChord::SPACE, UiKeyChord::ENTER];

/// The lines the legend has on a page, and on a pattern's page, whose keys need more so that every one shows: four at
/// most (the user, 2026-12-12); a page keeps them whatever its keys, so that it keeps its height.
pub const LEGEND_LINES: u32 = 2;
pub const PATTERN_LEGEND_LINES: u32 = 4;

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
    /// The legend at the glass's foot: the page's own keys that apply on it, wherever the keys are (the user,
    /// 2026-12-13), none of the window's own
    /// (which work everywhere), none whose action a button or a menu shows, and none pressed with Space or ENTER, which
    /// act everywhere (the user, 2026-12-12); and after them the Edit menu's Cut, Copy, Paste and Delete where they act
    /// on what the page's cursor is on (the user, 2026-12-14).
    pub fn of(window: &UiWindow) -> UiKeyLegend {
        let is_shown = |action: &&UiUserAction| {
            is_page_key(action.id) && !action.keys.iter().any(|key| EVERYWHERE_KEYS.contains(key))
        };
        let edits = UiEdit::ALL.into_iter().filter(|edit| window.edit_acts_on_page(*edit));
        let edits = edits.filter_map(|edit| find(edit.action()).map(|(_, action)| action));
        let keys = taking_keys_from(window, UiActionScope::Page)
            .filter(is_shown)
            .chain(edits)
            .filter_map(|action| {
                Some(UiLegendKey { keys: action.shown_keys()?, title: action.title.to_string() })
            });
        let is_pattern = window.page_address().is_pattern();
        let lines = if is_pattern { PATTERN_LEGEND_LINES } else { LEGEND_LINES };
        UiKeyLegend { keys: keys.collect(), lines }
    }
}
