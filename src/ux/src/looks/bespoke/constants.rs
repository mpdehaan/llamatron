// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The tabs the sidebar's pages name themselves: a pattern's tabs that draw it, and the one tab of a scale's or a draw's
//! page.

use llamatron_core::editing::tab_name::TabName;
use llamatron_strings::text::window::{
    MSG_WINDOW_GRID_TAB, MSG_WINDOW_KIT_TAB, MSG_WINDOW_ROLL_TAB,
};

/// The tabs of a pattern's page that draw it, after the pattern's own Details.
pub const KIT_TAB: TabName = TabName::new("kit", MSG_WINDOW_KIT_TAB);
pub const ROLL_TAB: TabName = TabName::new("roll", MSG_WINDOW_ROLL_TAB);
pub const GRID_TAB: TabName = TabName::new("grid", MSG_WINDOW_GRID_TAB);
/// The one tab a scale's or a draw's page places its settings on, which shows no row of tabs.
pub const NO_TAB: TabName = TabName::new("none", "");
