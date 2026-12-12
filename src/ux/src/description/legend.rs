// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The key legend at the foot of the glass, as the tracker's legend at the foot of its pages: the page's own keys
//! where the person is, from the one table of actions; and every key that acts there, as the keys list `F1` opens
//! shows them.

use serde::Serialize;
use ts_rs::TS;

use crate::actions::{is_page_key, taking_keys, UserAction};
use crate::keys::chords::KeyChord;
use crate::window::UxWindow;

/// The keys that act everywhere, which no legend shows.
const EVERYWHERE_KEYS: [KeyChord; 2] = [KeyChord::SPACE, KeyChord::ENTER];

/// The lines the legend has on a page (the user, 2026-12-11), and on a pattern's page, whose keys need more so that
/// every one shows (the user, 1244 A): its steps' open/close makes thirteen, four a line at 1280 wide.
pub const LEGEND_LINES: u32 = 2;
pub const PATTERN_LEGEND_LINES: u32 = 4;

/// Keys that act where the person is, in the table's order, and the lines the legend has on the page shown, the same
/// whatever the keys, so that the page keeps its height.
#[derive(Serialize, TS, Clone, Debug, PartialEq)]
pub struct KeyLegend {
    pub keys: Vec<LegendKey>,
    pub lines: u32,
}

/// One action of the legend: its keys as the tracker shows them, and its title.
#[derive(Serialize, TS, Clone, Debug, PartialEq)]
pub struct LegendKey {
    pub keys: String,
    pub title: String,
}

impl KeyLegend {
    /// The legend at the glass's foot: the page's own keys that apply where the person is, none of the window's own
    /// (which work everywhere), none whose action a button or a menu shows, and none pressed with Space or ENTER, which
    /// act everywhere (the user, 2026-12-12).
    pub fn of(window: &UxWindow) -> KeyLegend {
        let is_shown = |action: &&UserAction| {
            is_page_key(action.id) && !action.keys.iter().any(|key| EVERYWHERE_KEYS.contains(key))
        };
        KeyLegend::listing(window, taking_keys(window).filter(is_shown))
    }

    /// Every key that acts where the person is, for the keys list.
    pub fn every_key(window: &UxWindow) -> KeyLegend {
        KeyLegend::listing(window, taking_keys(window))
    }

    /// The actions with a key, each its keys beside its title, on the lines of the page shown.
    fn listing<'a>(window: &UxWindow, actions: impl Iterator<Item = &'a UserAction>) -> KeyLegend {
        let keys = actions.filter_map(|action| {
            Some(LegendKey { keys: action.shown_keys()?, title: action.title.to_string() })
        });
        let is_pattern = window.page_address().is_pattern();
        let lines = if is_pattern { PATTERN_LEGEND_LINES } else { LEGEND_LINES };
        KeyLegend { keys: keys.collect(), lines }
    }
}
