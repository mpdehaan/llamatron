// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The key legend at the foot of the glass, as the tracker's legend at the foot of its pages: the keys that act where
//! the person is, from the one table of actions, as the keys list `F1` opens shows them.

use serde::Serialize;
use ts_rs::TS;

use crate::actions::taking_keys;
use crate::window::UxWindow;

/// The keys that act where the person is, in the table's order.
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
    /// The legend for where the person is: every action the keys reach there that applies and has a key.
    pub fn of(window: &UxWindow) -> KeyLegend {
        let keys = taking_keys(window).filter_map(|action| {
            Some(LegendKey { keys: action.shown_keys()?, title: action.title.to_string() })
        });
        KeyLegend { keys: keys.collect() }
    }
}
