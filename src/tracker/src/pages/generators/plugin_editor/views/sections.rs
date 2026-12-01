// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A musician's table of the song's kinds of section, which shows no field of its own.

use crate::fields::field::Field;
use crate::pages::generators::plugin_editor::tables::SectionTable;
use crate::pages::generators::plugin_editor::views::View;
use crate::pages::generators::plugin_editor::Made;
use crate::tables::generator_views::SectionsView;

impl View for SectionsView {
    fn fields(&'static self, made: &mut Made<'_>) -> Vec<Field> {
        let table = SectionTable {
            caption: self.caption,
            plays: (self.plays, self.plays_label),
            played: (self.played, self.played_label),
            choices: self.played_choices,
        };
        made.section_table(table)
    }

    fn answers_its_field(&self) -> bool {
        false
    }
}
