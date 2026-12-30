// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A page's question of a step waiting on its answer before its edit is made: a pattern's row's, which the model asks,
//! a kit lane's number, and the number or the choice of a step on a setting's own editor, whose lines take a pattern's
//! rows' keys.

use llamatron_core::editing::text_limit::TextLimit;
use llamatron_model::commands::dialog::{Check, Dialog};
use llamatron_model::pages::pattern_rows::box_lines::ClipSetting;
use llamatron_model::pages::pattern_rows::edits::RowQuestion;

use crate::pattern_page::PatternPage;

/// A question of a page of steps waiting on its prompt: a row of a pattern's step's, a setting of the clip that the
/// pattern was opened from, the number in the lane under a kit's cursor, or the number of a step of a setting's own
/// editor, by the step's place from 0.
#[derive(Clone, Debug, PartialEq)]
pub enum PageQuestion {
    Row { at: StepRowPlace, question: Box<RowQuestion> },
    Clip(ClipSetting),
    Lane,
    EditorStep(usize),
}

/// Where a row of a pattern's step stands: the pattern by name, the step, counted from 0, and the row by its word.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StepRowPlace {
    pub name: String,
    pub step: usize,
    pub row: String,
}

impl PatternPage<'_> {
    /// The number in the lane under a kit's cursor asked in a box holding it, empty for the velocity of a hit at the
    /// Default velocity, titled as the lane; none off a hit.
    pub fn lane_prompt(&self) -> Option<Dialog> {
        let hit = self.hit()?;
        let lane = self.view.kit().stepped_lane();
        let number = lane.number(hit).map_or(String::new(), |number| number.to_string());
        let check = Check::Text(TextLimit::ONE_LINE);
        Some(Dialog::text_input(lane.title().to_string(), number, check))
    }
}
