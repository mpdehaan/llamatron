// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A pattern's page's edits of a pattern through its own methods, for every front end: a step put in or taken out, and
//! the entry sizes its notes are drawn in.

use llamatron_math::Rational;
use llamatron_model::objects::pattern::{Pattern, ENTRY_SIZE};

use crate::document::Document;

/// The entry sizes a pattern's Entry size offers after the song's: every length its setting offers.
pub fn entry_sizes() -> Vec<Rational> {
    ENTRY_SIZE.kind().lengths()
}

impl Document {
    /// Changes a pattern through its own methods; refused, the pattern as it was, where they refuse. A name the set
    /// holds no pattern by changes nothing.
    pub fn change_pattern(
        &mut self,
        name: &str,
        change: impl FnOnce(&mut Pattern) -> Result<(), String>,
    ) -> Result<(), String> {
        let Some(mut changed) = self.setlist().pattern(name).cloned() else {
            return Ok(());
        };
        change(&mut changed)?;
        self.change_set(|setlist| {
            if let Some(pattern) = setlist.pattern_mut(name) {
                *pattern = changed;
            }
        });
        Ok(())
    }

    /// Puts a blank step into a pattern before a step, the steps after it moving on one.
    pub fn insert_pattern_step(&mut self, name: &str, step: usize) -> Result<(), String> {
        self.change_pattern(name, |pattern| {
            pattern.insert_step(step).map_err(|problem| problem.error.into_message())
        })
    }

    /// Takes a step out of a pattern, the steps after it moving back one.
    pub fn remove_pattern_step(&mut self, name: &str, step: usize) -> Result<(), String> {
        self.change_pattern(name, |pattern| {
            pattern.remove_step(step).map_err(|problem| problem.error.into_message())
        })
    }
}
