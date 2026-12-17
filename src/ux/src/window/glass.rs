// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! How the glass looks, which a person changes from the window: the color of its backlight, which the top bar's paint
//! roller steps through, and the size of its type.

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

/// The sizes of the glass's type that Larger Type and Smaller Type step through, as percentages of the size its tokens
/// declare.
pub const TYPE_SIZES: [u16; 9] = [80, 90, 100, 110, 120, 130, 140, 150, 160];
/// The size the glass's type starts at, one step above its tokens' size.
const FIRST_TYPE_SIZE: usize = 3;

/// The size of the glass's type, one of `TYPE_SIZES` by its place.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UiTypeSize {
    at: usize,
}

/// A step of the glass's type size: a size larger or a size smaller.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UiTypeSizeStep {
    Larger,
    Smaller,
}

impl Default for UiTypeSize {
    fn default() -> UiTypeSize {
        UiTypeSize { at: FIRST_TYPE_SIZE }
    }
}

impl UiTypeSize {
    /// The size a step from this one, staying at the largest or smallest.
    fn stepped(self, step: UiTypeSizeStep) -> UiTypeSize {
        let at = match step {
            UiTypeSizeStep::Larger => (self.at + 1).min(TYPE_SIZES.len() - 1),
            UiTypeSizeStep::Smaller => self.at.saturating_sub(1),
        };
        UiTypeSize { at }
    }

    /// The size as a percentage of the size the glass's tokens declare.
    pub fn percent(self) -> u16 {
        TYPE_SIZES[self.at]
    }
}

impl UiWindow {
    /// Light every glass in the next color.
    pub(crate) fn step_glass_color(&mut self) {
        self.glass_color = self.glass_color.next();
    }

    /// Make the glass's type a size larger or smaller.
    pub(crate) fn step_type_size(&mut self, step: UiTypeSizeStep) {
        self.type_size = self.type_size.stepped(step);
    }
}
