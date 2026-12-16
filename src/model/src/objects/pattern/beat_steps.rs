// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The steps of a pattern that start a bar or a beat, in its time signature at its step size, which every view of the
//! pattern draws its lines at.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_math::Rational;

use crate::addresses::scope::ReadScope;
use crate::objects::pattern::{Pattern, TIME_SIGNATURE};

/// The steps that start a bar, and the steps that start a beat, a bar's first step among them.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BeatSteps {
    bars: Vec<usize>,
    beats: Vec<usize>,
}

impl BeatSteps {
    /// A pattern's, in its own time signature, else the song's of a scope, at its step size.
    pub fn of(pattern: &Pattern, scope: ReadScope<'_>) -> BeatSteps {
        let signature =
            pattern.own(&TIME_SIGNATURE).unwrap_or_else(|| scope.song().get(&TIME_SIGNATURE));
        let step_size = scope.setlist().pattern_step_size(pattern);
        let mut steps = BeatSteps::default();
        for step in 0..pattern.step_count().max(0) as usize {
            let time = step_size * Rational::whole(step as i128);
            if signature.starts_a_bar(time) {
                steps.bars.push(step);
            }
            if signature.starts_a_beat(time) {
                steps.beats.push(step);
            }
        }
        steps
    }

    pub fn is_bar(&self, step: usize) -> bool {
        self.bars.contains(&step)
    }

    pub fn is_beat(&self, step: usize) -> bool {
        self.beats.contains(&step)
    }
}
