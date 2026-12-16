// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A pattern's page's edits of a pattern through its own methods, for every front end: a step put in or taken out.

use llamatron_core::editing::refused::Refused;
use llamatron_model::objects::pattern::Pattern;

use crate::document::Document;

impl Document {
    /// Changes a pattern through its own methods; refused, the pattern as it was, where they refuse. A name the set
    /// holds no pattern by changes nothing.
    pub fn change_pattern(
        &mut self,
        name: &str,
        change: impl FnOnce(&mut Pattern) -> Result<(), Refused>,
    ) -> Result<(), Refused> {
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
}
