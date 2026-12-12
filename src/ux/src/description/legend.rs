// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The key legend at the foot of the glass, as the tracker's legend at the foot of its pages: the page's own keys
//! where the person is, from the one table of actions; and every key that acts there, as the keys list `F1` opens
//! shows them.

use serde::Serialize;
use ts_rs::TS;

use crate::actions::{is_page_key, taking_keys, UserAction};
use crate::window::UxWindow;

/// Keys that act where the person is, in the table's order.
#[derive(Serialize, TS, Clone, Debug, PartialEq)]
pub struct KeyLegend {
    pub keys: Vec<LegendKey>,
}

/// One action of the legend: its keys as the tracker shows them, and its title.
#[derive(Serialize, TS, Clone, Debug, PartialEq)]
pub struct LegendKey {
    pub keys: String,
    pub title: String,
}

impl KeyLegend {
    /// The legend at the glass's foot: the page's own keys that apply where the person is, none of the window's own
    /// (which work everywhere) and none whose action a button or a menu shows.
    pub fn of(window: &UxWindow) -> KeyLegend {
        KeyLegend::listing(taking_keys(window).filter(|action| is_page_key(action.id)))
    }

    /// Every key that acts where the person is, for the keys list.
    pub fn every_key(window: &UxWindow) -> KeyLegend {
        KeyLegend::listing(taking_keys(window))
    }

    /// The actions with a key, each its keys beside its title.
    fn listing<'a>(actions: impl Iterator<Item = &'a UserAction>) -> KeyLegend {
        let keys = actions.filter_map(|action| {
            Some(LegendKey { keys: action.shown_keys()?, title: action.title.to_string() })
        });
        KeyLegend { keys: keys.collect() }
    }
}
