// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! How the glass looks, which a person changes from the window: the color of its backlight, which the top bar's paint
//! roller steps through, and whether the legend at the glass's foot shows its keys, which the sidebar's foot's legend
//! button shows and hides.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::window::UiWindow;

/// The glass's backlight, every glass in the window lit alike: green, as it starts, then electric blue, red and white,
/// each with its texture (the user, 2026-12-14).
#[derive(Serialize, Deserialize, TS, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum UiGlassColor {
    #[default]
    Green,
    Blue,
    Red,
    White,
}

impl UiGlassColor {
    /// The colors in the order the paint roller steps through them.
    pub const ALL: [UiGlassColor; 4] =
        [UiGlassColor::Green, UiGlassColor::Blue, UiGlassColor::Red, UiGlassColor::White];

    /// The color after this one, the first after the last.
    pub fn next(self) -> UiGlassColor {
        let at = UiGlassColor::ALL.iter().position(|color| *color == self).unwrap_or_default();
        UiGlassColor::ALL[(at + 1) % UiGlassColor::ALL.len()]
    }
}

impl UiWindow {
    /// Light every glass in the next color.
    pub(crate) fn step_glass_color(&mut self) {
        self.glass_color = self.glass_color.next();
    }

    /// Show the legend's keys where they are hidden, and hide them where they show; the legend keeps its room.
    pub(crate) fn show_or_hide_legend(&mut self) {
        self.is_legend_shown = !self.is_legend_shown;
    }

    pub(crate) fn is_legend_shown(&self) -> bool {
        self.is_legend_shown
    }
}
