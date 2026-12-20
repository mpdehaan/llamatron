// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What is written to one step of a pattern's rows as one operation: its sound cleared, its rows written and its
//! statement written, as a key on a row, the Chord dialog and the Keyswitch dialog write them.

use llamatron_core::data::Data;
use llamatron_core::editing::refused::Refused;

use crate::commands::operation::{Operation, Target};
use crate::commands::outcome::Outcome;
use crate::file::constants::file_format::{PatternRowWords, PITCH_ROWS};

/// What is written to a step: whether its sound is cleared first, each row by its word with its value, none taking the
/// value away, and a statement by its kind.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct StepRows {
    pub clear_sound: bool,
    pub writes: Vec<(String, Option<Data>)>,
    pub statement: Option<(&'static str, Option<Data>)>,
}

/// The step of a pattern a write is made to, with what is written.
#[derive(Clone, Debug, PartialEq)]
pub struct StepWrite {
    pub name: String,
    pub step: usize,
    pub rows: StepRows,
}

/// What a write makes of a step, as one change: its sound cleared, its rows written, its statement written; refused,
/// the pattern as it was, where the pattern refuses any part.
pub static WRITE_STEP: Operation = Operation::on_cell(|scope, request, _| {
    let Target::Step(write) = &request.target else { return Ok(Outcome::default()) };
    let Some(pattern) = scope.setlist.pattern_mut(&write.name) else {
        return Ok(Outcome::default());
    };
    let (step, rows) = (write.step, &write.rows);
    if rows.clear_sound {
        pattern.clear_sound(step).map_err(Refused::from)?;
    }
    for (row, value) in &rows.writes {
        pattern.set_value(row, step, value.clone()).map_err(Refused::from)?;
    }
    if let Some((kind, statement)) = &rows.statement {
        pattern.set_statement(kind, step, statement.as_ref()).map_err(Refused::from)?;
    }
    Ok(Outcome::default())
});

impl StepRows {
    /// One row of the step written.
    pub fn write(row: &str, value: Option<Data>) -> StepRows {
        StepRows { writes: vec![(row.to_string(), value)], ..StepRows::default() }
    }

    /// The keyswitch slots a step plays written, in order, each once; none where it plays none.
    pub fn from_slots(mut slots: Vec<usize>) -> StepRows {
        slots.sort_unstable();
        slots.dedup();
        let written = (!slots.is_empty())
            .then(|| Data::List(slots.into_iter().map(|slot| Data::Whole(slot as i128)).collect()));
        StepRows::write(PatternRowWords::KEYSWITCH, written)
    }

    /// Whether a row that makes the step's pitch is written (`PITCH_ROWS`), so that the note it writes can be heard.
    pub fn writes_pitch(&self) -> bool {
        self.writes.iter().any(|(row, _)| PITCH_ROWS.contains(&row.as_str()))
    }

    /// Whether anything is written.
    pub fn changes(&self) -> bool {
        !self.writes.is_empty() || self.clear_sound || self.statement.is_some()
    }
}
