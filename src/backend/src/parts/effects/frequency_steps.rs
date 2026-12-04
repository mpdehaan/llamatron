// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The frequencies an equalizer's setting steps through: each step's word in the set file, its name in the picker and
//! its hertz, and the place across them, evenly in pitch, that a knob moved by the Mod Matrix sweeps through.

use crate::parts::Control;

/// The hertz an Off step stands for, which is no frequency at all.
const OFF_HERTZ: f64 = 0.0;

/// A setting's frequency steps in order: their words, their names and their hertz, side by side, and the word it
/// starts on. An Off step, where there is one, comes first.
#[derive(Clone, Copy, Debug)]
pub struct FrequencySteps {
    pub words: &'static [&'static str],
    pub shown: &'static [&'static str],
    pub hertz: &'static [f64],
    pub start: &'static str,
}

impl FrequencySteps {
    /// The setting's control: a choice of its steps, each shown by its name.
    pub const fn control(&self) -> Control {
        Control::choice(self.words, self.shown)
    }

    /// The hertz of a word, else of the word it starts on; None for Off.
    pub fn hertz_of(&self, word: &str) -> Option<f64> {
        let index = self.index_of(word).or(self.index_of(self.start))?;
        let hertz = *self.hertz.get(index)?;
        (hertz > OFF_HERTZ).then_some(hertz)
    }

    fn index_of(&self, word: &str) -> Option<usize> {
        self.words.iter().position(|each| *each == word)
    }

    /// The lowest and highest hertz of its steps, Off left out.
    fn span(&self) -> (f64, f64) {
        let lowest = self.hertz.iter().copied().find(|hertz| *hertz > OFF_HERTZ);
        let highest = self.hertz.last().copied();
        (lowest.unwrap_or(OFF_HERTZ), highest.unwrap_or(OFF_HERTZ))
    }

    /// The place of some hertz across the steps, from 0 at the lowest to 1 at the highest, evenly in pitch.
    pub fn place_of(&self, hertz: f64) -> f64 {
        let (lowest, highest) = self.span();
        ((hertz / lowest).ln() / (highest / lowest).ln()).clamp(0.0, 1.0)
    }

    /// The hertz at a place across the steps, from 0 at the lowest to 1 at the highest, evenly in pitch.
    pub fn hertz_at(&self, place: f64) -> f64 {
        let (lowest, highest) = self.span();
        lowest * (highest / lowest).powf(place)
    }
}
