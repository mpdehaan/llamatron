// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The pickers a setting's ENTER opens: a name among some, after a first row that gives the setting back, and choices
//! each with what it does said beside it.

use llamatron_model::file::data::Data;
use llamatron_names::fill;
use llamatron_strings::{marks, named};

use crate::fields::question::Question;
use crate::ui::text::{cell_width, padded};

/// The answer a picker gives for its first row, the value taken from above or none.
pub const FROM_ABOVE: &str = "";

/// The picker of a value taken from above, shown first as `above`, or one of a list of names, opening on the current
/// one.
pub fn name_or_above_asked(
    title: &str,
    above: &str,
    names: Vec<String>,
    current: Option<&str>,
) -> Question {
    let mut options = vec![above.to_string()];
    options.extend(names.iter().cloned());
    let mut choices = vec![FROM_ABOVE.to_string()];
    choices.extend(names);
    Question::choice_on(title, options, choices, current.unwrap_or(FROM_ABOVE))
}

/// The picker of a name among some, with nothing from above to take, as a track's instrument, which is changed but
/// never taken away: it opens on the current name, or on the first where there is none.
pub fn name_asked(title: &str, names: Vec<String>, current: Option<&str>) -> Question {
    let first = names.first().cloned().unwrap_or_default();
    Question::choice_on(title, names.clone(), names, current.unwrap_or(&first))
}

/// The value a picker's answer stores: the name chosen, or None for the first row.
pub fn chosen_name(chosen: &str) -> Option<Data> {
    (chosen != FROM_ABOVE).then(|| Data::text(chosen))
}

/// One line for each name and what it does, the descriptions lined up, for a picker's rows.
pub fn lined_up(rows: &[(String, String)]) -> Vec<String> {
    let widest = rows
        .iter()
        .map(|(name, _)| cell_width(name))
        .max()
        .unwrap_or(0);
    rows.iter().map(|row| described_line(row, widest)).collect()
}

/// A name padded to a width, then what it does.
fn described_line((name, description): &(String, String), width: usize) -> String {
    let padded = padded(name, width);
    let line = named(
        marks::MSG_COLUMN_LINE,
        &[
            (fill::NAME, padded.as_str().into()),
            (fill::DESCRIPTION, description.as_str().into()),
        ],
    );
    line.trim_end().to_string()
}
