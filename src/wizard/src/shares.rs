// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A list of choices with a share each, drawn by weight, and its variety as an effective number: one divided by the
//! sum of its squared shares, so that four equal entries count as 4 and one dominant entry counts as nearly 1
//! (WIZ-62.5).

use llamatron_math::mersenne_twister::MersenneTwister;

/// One choice and its weight among the list's.
pub struct Share<T: 'static> {
    pub value: T,
    pub weight: f64,
}

/// A choice and its weight, as a subgenre's file writes it.
pub const fn share<T>(value: T, weight: f64) -> Share<T> {
    Share { value, weight }
}

/// Choices with their weights. A subgenre's list is never empty, which its tests hold.
pub struct Shares<T: 'static> {
    entries: &'static [Share<T>],
}

impl<T> Shares<T> {
    pub const fn new(entries: &'static [Share<T>]) -> Shares<T> {
        Shares { entries }
    }

    pub fn entries(&self) -> &'static [Share<T>] {
        self.entries
    }

    /// One choice, drawn by weight.
    pub fn draw(&self, generator: &mut MersenneTwister) -> &'static T {
        let weights: Vec<f64> = self.entries.iter().map(|share| share.weight).collect();
        let drawn = generator.choices_places(weights.len(), Some(&weights), 1);
        let place = drawn.first().copied().unwrap_or(0);
        &self.entries[place].value
    }

    /// One choice drawn by its weight times how well it fits, so that a choice that fits better is likelier and every
    /// choice stays possible; the same as a plain draw where every choice fits alike.
    pub fn draw_by_fit(
        &self,
        fit: impl Fn(&T) -> f64,
        generator: &mut MersenneTwister,
    ) -> &'static T {
        let weights: Vec<f64> = self
            .entries
            .iter()
            .map(|share| share.weight * fit(&share.value))
            .collect();
        let drawn = generator.choices_places(weights.len(), Some(&weights), 1);
        let place = drawn.first().copied().unwrap_or(0);
        &self.entries[place].value
    }

    /// One choice drawn by weight from those allowed; None where none is.
    pub fn draw_among(
        &self,
        is_allowed: impl Fn(&T) -> bool,
        generator: &mut MersenneTwister,
    ) -> Option<&'static T> {
        let allowed: Vec<&'static Share<T>> = self
            .entries
            .iter()
            .filter(|share| is_allowed(&share.value))
            .collect();
        let weights: Vec<f64> = allowed.iter().map(|share| share.weight).collect();
        if weights.is_empty() {
            return None;
        }
        let drawn = generator.choices_places(weights.len(), Some(&weights), 1);
        let place = drawn.first().copied().unwrap_or(0);
        Some(&allowed[place].value)
    }

    /// How many equally likely choices the list is worth.
    pub fn effective_number(&self) -> f64 {
        let total: f64 = self.entries.iter().map(|share| share.weight).sum();
        let squares: f64 = self
            .entries
            .iter()
            .map(|share| (share.weight / total) * (share.weight / total))
            .sum();
        1.0 / squares
    }
}
