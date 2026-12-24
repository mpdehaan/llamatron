// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! How the glass looks, which a person changes from the window: the color of its backlight, which the top bar's paint
//! roller steps through, and the size of its type, which is a global setting.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_model::objects::global::type_size::{TYPE_SIZE, TYPE_SIZES};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::window::UiWindow;

/// The glass's backlight, every glass in the window lit alike: green, as it starts, then electric blue, each with its
/// texture (the user, 2026-12-14; red and white removed, 2026-12-17).
#[derive(Serialize, Deserialize, TS, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum UiGlassColor {
    #[default]
    Green,
    Blue,
}

impl UiGlassColor {
    /// The colors in the order the paint roller steps through them.
    pub const ALL: [UiGlassColor; 2] = [UiGlassColor::Green, UiGlassColor::Blue];

    /// The color after this one, the first after the last.
    pub fn next(self) -> UiGlassColor {
        let at = UiGlassColor::ALL.iter().position(|color| *color == self).unwrap_or_default();
        UiGlassColor::ALL[(at + 1) % UiGlassColor::ALL.len()]
    }
}

/// A step of the glass's type size: a size larger or a size smaller.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UiTypeSizeStep {
    Larger,
    Smaller,
}

impl UiTypeSizeStep {
    /// The size this step from another, the same at the largest or smallest.
    fn after(self, size: i64) -> i64 {
        let next = match self {
            UiTypeSizeStep::Larger => TYPE_SIZES.into_iter().find(|each| *each > size),
            UiTypeSizeStep::Smaller => TYPE_SIZES.into_iter().rfind(|each| *each < size),
        };
        next.unwrap_or(size)
    }
}

impl UiWindow {
    /// Light every glass in the next color.
    pub(crate) fn step_glass_color(&mut self) {
        self.glass_color = self.glass_color.next();
    }

    /// The size of the glass's type, as a percentage of the size its tokens declare.
    pub(crate) fn type_size(&self) -> i64 {
        self.session.document.global().get(&TYPE_SIZE)
    }

    /// Make the glass's type a size larger or smaller, saved with the global settings.
    pub(crate) fn step_type_size(&mut self, step: UiTypeSizeStep) {
        let size = step.after(self.type_size());
        let edited = self.session.edit(|scope, _| Ok(scope.global.set(&TYPE_SIZE, Some(size))?));
        if let Err(refusal) = edited {
            self.session.show_refusal(refusal);
        }
    }
}
