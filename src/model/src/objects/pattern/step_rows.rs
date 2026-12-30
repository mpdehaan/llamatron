// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What is written to one step of a pattern's rows as one operation, as a key on a row writes it.

use llamatron_core::data::Data;

use crate::commands::operation::{Operation, Target};
use crate::commands::outcome::Outcome;
use crate::file::constants::file_format::PatternRowWords;

/// What is written to a step: each row by its word with its value, none taking the value away.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct StepRows {
    pub writes: Vec<(String, Option<Data>)>,
}

/// The step of a pattern a write is made to, with what is written.
#[derive(Clone, Debug, PartialEq)]
pub struct StepWrite {
    pub name: String,
    pub step: usize,
    pub rows: StepRows,
}

/// What a write makes of a step, as one change: its rows written, the note heard where its pitch was written; refused,
/// the pattern as it was, where the pattern refuses any part.
pub static WRITE_STEP: Operation = Operation::on_cell(|scope, request, _| {
    let Target::Step(write) = &request.target else { return Ok(Outcome::default()) };
    let Some(pattern) = scope.setlist.pattern_mut(&write.name) else {
        return Ok(Outcome::default());
    };
    pattern.edit_heard(write.step, |pattern| {
        for (row, value) in &write.rows.writes {
            pattern.set_value(row, write.step, value.clone())?;
        }
        Ok(())
    })
});

impl StepRows {
    /// One row of the step written.
    pub fn write(row: &str, value: Option<Data>) -> StepRows {
        StepRows { writes: vec![(row.to_string(), value)] }
    }

    /// The keyswitch slots a step plays written, in order, each once; none where it plays none.
    pub fn from_slots(mut slots: Vec<usize>) -> StepRows {
        slots.sort_unstable();
        slots.dedup();
        let written = (!slots.is_empty())
            .then(|| Data::List(slots.into_iter().map(|slot| Data::Whole(slot as i128)).collect()));
        StepRows::write(PatternRowWords::KEYSWITCH, written)
    }

    /// Whether anything is written.
    pub fn changes(&self) -> bool {
        !self.writes.is_empty()
    }
}
