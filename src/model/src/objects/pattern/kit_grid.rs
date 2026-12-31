// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A kit's pattern as rows of notes: a row a drum, numbered from the lowest, and each hit a note of one step.

use llamatron_math::Rational;

use crate::addresses::scope::ReadScope;
use crate::objects::pattern::kit_hits::KitHit;
use crate::objects::pattern::kit_rows::{fixed_kit_rows, kit_rows, rows_from_highest, KitRow};
use crate::objects::pattern::roll_notes::RollNote;
use crate::objects::pattern::Pattern;

pub struct KitGrid<'a> {
    pub pattern: &'a Pattern,
    drums: Vec<KitRow>,
}

impl<'a> KitGrid<'a> {
    /// The pattern of a name; while a hit is dragged its rows are fixed, by the sounds they had as the drag began, so
    /// that a drum the kit has no voice for does not go as its only hit leaves it.
    pub fn of(scope: ReadScope<'a>, name: &str, fixed_sounds: Option<&[i64]>) -> KitGrid<'a> {
        #[expect(
            clippy::expect_used,
            reason = "a front end closes a pattern's page when its pattern is gone, and follows its renames"
        )]
        let pattern = scope.setlist().pattern(name).expect("the page's pattern is in the set");
        let drums = match fixed_sounds {
            Some(sounds) => fixed_kit_rows(scope, name, sounds),
            None => kit_rows(scope, name, None),
        };
        KitGrid { pattern, drums }
    }

    /// The drums, from the lowest row.
    pub fn drums(&self) -> &[KitRow] {
        &self.drums
    }

    pub fn sounds(&self) -> Vec<i64> {
        self.drums.iter().map(|drum| drum.sound).collect()
    }

    /// The numbers of the rows, from the highest.
    pub fn rows(&self) -> Vec<i64> {
        rows_from_highest(&self.drums).map(|(number, _)| number).collect()
    }

    /// A row's drum, the highest row's for a number past it.
    pub fn drum(&self, row: i64) -> &KitRow {
        &self.drums[self.nearest_row(row) as usize]
    }

    pub fn nearest_row(&self, row: i64) -> i64 {
        row.min(self.drums.len() as i64 - 1)
    }

    pub fn hit(&self, row: i64, step: usize) -> Option<KitHit> {
        self.pattern.hits().at(self.drum(row).sound, step)
    }

    pub fn note_on(&self, row: i64, step: usize) -> Option<RollNote> {
        self.hit(row, step).map(|_| RollNote::new(row, step, Rational::whole(1)))
    }

    pub fn has_hit(&self, row: i64) -> bool {
        self.pattern.hits().sounds().contains(&self.drum(row).sound)
    }
}
