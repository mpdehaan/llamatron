// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A list of choices with a share each, drawn by weight, and its variety as an effective number: one divided by the
//! sum of its squared shares, so that four equal entries count as 4 and one dominant entry counts as nearly 1
//! (WIZ-62.5).

use llamatron_math::mersenne_twister::MersenneTwister;

/// One choice and its weight among the list's.
#[derive(Clone)]
pub struct Weighted<T: 'static> {
    pub value: T,
    pub weight: f64,
}

/// A choice and its weight, as a subgenre's file writes it.
pub(crate) const fn share<T>(value: T, weight: f64) -> Weighted<T> {
    Weighted { value, weight }
}

/// Choices with their weights. A subgenre's list is never empty, which its tests hold.
#[derive(Clone)]
pub struct WeightedChoices<T: 'static> {
    entries: &'static [Weighted<T>],
}

impl<T> WeightedChoices<T> {
    pub(crate) const fn new(entries: &'static [Weighted<T>]) -> WeightedChoices<T> {
        WeightedChoices { entries }
    }

    pub fn entries(&self) -> &'static [Weighted<T>] {
        self.entries
    }

    /// The choice of the greatest weight, the first of those that share it: the one a page shows until a person chooses.
    pub(crate) fn usual(&self) -> &'static T {
        // `max_by` gives the last of the greatest, which from the list's end is the first of them in the list.
        let by_weight =
            |share: &&Weighted<T>, other: &&Weighted<T>| share.weight.total_cmp(&other.weight);
        let heaviest = self.entries.iter().rev().max_by(by_weight);
        &heaviest.unwrap_or(&self.entries[0]).value
    }

    /// One choice, drawn by weight.
    pub(crate) fn draw(&self, generator: &mut MersenneTwister) -> &'static T {
        let weights: Vec<f64> = self.entries.iter().map(|share| share.weight).collect();
        let drawn = generator.choices_places(weights.len(), Some(&weights), 1);
        let place = drawn.first().copied().unwrap_or(0);
        &self.entries[place].value
    }

    /// One choice drawn by its weight times how well it fits, so that a choice that fits better is likelier and every
    /// choice stays possible; the same as a plain draw where every choice fits alike.
    pub(crate) fn draw_by_fit(
        &self,
        fit: impl Fn(&T) -> f64,
        generator: &mut MersenneTwister,
    ) -> &'static T {
        let weights: Vec<f64> =
            self.entries.iter().map(|share| share.weight * fit(&share.value)).collect();
        let drawn = generator.choices_places(weights.len(), Some(&weights), 1);
        let place = drawn.first().copied().unwrap_or(0);
        &self.entries[place].value
    }

    /// One choice drawn by weight from those allowed; None where none is.
    pub(crate) fn draw_among(
        &self,
        is_allowed: impl Fn(&T) -> bool,
        generator: &mut MersenneTwister,
    ) -> Option<&'static T> {
        let allowed: Vec<&'static Weighted<T>> =
            self.entries.iter().filter(|share| is_allowed(&share.value)).collect();
        let weights: Vec<f64> = allowed.iter().map(|share| share.weight).collect();
        if weights.is_empty() {
            return None;
        }
        let drawn = generator.choices_places(weights.len(), Some(&weights), 1);
        let place = drawn.first().copied().unwrap_or(0);
        Some(&allowed[place].value)
    }
}
