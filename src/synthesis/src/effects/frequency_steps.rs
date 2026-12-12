// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The frequencies an equalizer's setting steps through, in hertz, and the place across them, evenly in pitch, that a
//! knob moved by the Mod Matrix sweeps through.

use llamatron_core::editing::kinds::step::ListedNumber;
use llamatron_core::editing::setting_declaration::SettingDeclaration;
use llamatron_strings::shown;

use crate::declared;

/// The hertz an Off step stands for, which is no frequency at all.
pub(crate) const OFF_HERTZ: i64 = 0;

/// A setting's frequency steps in order, in hertz, and the one it starts on. An Off step, where there is one, comes
/// first, as 0.
#[derive(Clone, Copy, Debug)]
pub(crate) struct FrequencySteps {
    pub(crate) hertz: &'static [i64],
    pub(crate) start: i64,
}

impl FrequencySteps {
    /// The setting's key: a choice of its steps, each shown in hertz, starting on its start.
    pub(crate) const fn key(
        &self,
        name: &'static str,
        label: &'static str,
    ) -> SettingDeclaration<ListedNumber> {
        declared::steps(name, label, self.hertz, shown::frequency).defaulting_to(self.start)
    }

    /// The hertz of a stored step, else of the step it starts on; None for Off.
    pub(crate) fn hertz_of(&self, stored: i64) -> Option<f64> {
        let step = if self.hertz.contains(&stored) { stored } else { self.start };
        (step > OFF_HERTZ).then_some(step as f64)
    }

    /// The lowest and highest hertz of its steps, Off left out.
    fn span(&self) -> (f64, f64) {
        let lowest = self.hertz.iter().copied().find(|hertz| *hertz > OFF_HERTZ);
        let highest = self.hertz.last().copied();
        (lowest.unwrap_or(OFF_HERTZ) as f64, highest.unwrap_or(OFF_HERTZ) as f64)
    }

    /// The place of some hertz across the steps, from 0 at the lowest to 1 at the highest, evenly in pitch.
    pub(crate) fn place_of(&self, hertz: f64) -> f64 {
        let (lowest, highest) = self.span();
        ((hertz / lowest).ln() / (highest / lowest).ln()).clamp(0.0, 1.0)
    }

    /// The hertz at a place across the steps, from 0 at the lowest to 1 at the highest, evenly in pitch.
    pub(crate) fn hertz_at(&self, place: f64) -> f64 {
        let (lowest, highest) = self.span();
        lowest * (highest / lowest).powf(place)
    }
}
