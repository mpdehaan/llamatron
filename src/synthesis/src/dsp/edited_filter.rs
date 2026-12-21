// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A filter whose corner an edit can move while it sounds: the old filter, its coefficients and its state as the edit
//! found them, runs on beside the new one, and the sound blends from the old one's to the new one's as the edit's move
//! runs out, so that a corner moved far never clicks (a filter's state carried to new coefficients rings with a step
//! where it meets them).

use crate::dsp::smoother::EditShare;

/// A filter a sample at a time, whose state another of its kind can take over and which can copy another whole.
pub(crate) trait SampleFilter {
    /// One sample through the filter.
    fn process(&mut self, input: f64) -> f64;
    /// Go on from where another's state stands, at its own coefficients.
    fn carry(&mut self, from: &Self);
    /// Become a copy of another, its coefficients and its state, making nothing new.
    fn copy_from(&mut self, from: &Self);
    /// Whether it answers every sound as another does.
    fn has_same_response(&self, other: &Self) -> bool;
    /// Back to rest.
    fn reset(&mut self);
}

/// A filter an edit's new corner glides into from the old one's, with the level its sound is turned by after it, which
/// glides in the same blend, so that a level and a shelf that undo each other stay undone through the glide.
pub(crate) struct EditedFilter<F: SampleFilter> {
    own: F,
    old: F,
    own_level: f64,
    old_level: f64,
    edit: EditShare,
}

/// The level of a filter heard as it is.
const WHOLE: f64 = 1.0;

impl<F: SampleFilter + Clone> EditedFilter<F> {
    /// A filter no edit has moved, heard as it is, at a sample rate.
    pub(crate) fn new(filter: F, rate: f64) -> EditedFilter<F> {
        let edit = EditShare::settled(rate);
        EditedFilter { old: filter.clone(), own: filter, own_level: WHOLE, old_level: WHOLE, edit }
    }

    /// The filter with its sound turned by a level, as a gain, after it.
    pub(crate) fn with_level(mut self, level: f64) -> EditedFilter<F> {
        (self.own_level, self.old_level) = (level, level);
        self
    }
}

impl<F: SampleFilter> EditedFilter<F> {
    /// Go on from the filter an edit replaces: its state taken over at this one's coefficients, and, where the two answer
    /// differently, the old one running on beside it at its own level until the edit's move runs out.
    pub(crate) fn carry(&mut self, from: &EditedFilter<F>) {
        self.own.carry(&from.own);
        if !self.own.has_same_response(&from.own) || self.own_level != from.own_level {
            self.old.copy_from(&from.own);
            self.old_level = from.own_level;
            self.edit.start();
        }
    }

    /// The filter itself, as no edit moves it.
    pub(crate) fn filter_mut(&mut self) -> &mut F {
        &mut self.own
    }

    /// Back to rest, the old filter with it.
    pub(crate) fn reset(&mut self) {
        self.own.reset();
        self.old.reset();
    }

    /// One sample through the filter, blended from the old one's while an edit's move is left.
    #[inline]
    pub(crate) fn process(&mut self, input: f64) -> f64 {
        let own = self.own.process(input) * self.own_level;
        if !self.edit.is_moving() {
            return own;
        }
        let left = self.edit.next_left();
        own + (self.old.process(input) * self.old_level - own) * left
    }
}
