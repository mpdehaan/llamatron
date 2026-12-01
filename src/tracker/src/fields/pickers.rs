// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The pickers a setting's ENTER opens: a name among some, after a first row that gives the setting back, and choices
//! each with what it does said beside it.

use llamatron_engine::groove::FACTORY_GROOVES;
use llamatron_model::file::data::Data;
use llamatron_model::schema::tables::file_format::Section;
use llamatron_names::fill;
use llamatron_strings::{labels, marks, named};

use crate::fields::question::Question;
use crate::settings::sorted_names;
use crate::ui::app::App;
use crate::ui::text::{cell_width, padded};

/// The answer a picker gives for its first row, the value taken from above or none.
pub const FROM_ABOVE: &str = "";

/// The answer a groove picker gives for playing straight, which no groove's name can be.
const GROOVE_OFF: &str = "\0off";

/// A percentage that leaves what it scales as written: a velocity, or a tempo.
pub const AS_WRITTEN: i64 = 100;

/// A percentage as a field shows it.
pub fn percent_shown(percent: i64) -> String {
    named(marks::MSG_PERCENT_SHOWN, &[(fill::PERCENT, percent.into())])
}

/// Every groove a song can choose: the factory ones, then the set's own.
pub fn groove_names(app: &App) -> Vec<String> {
    let mut names = Vec::new();
    for (name, _, _) in FACTORY_GROOVES {
        names.push(name.to_string());
    }
    for (name, _) in app.document.get_setlist().items(Section::GROOVES) {
        names.push(name.clone());
    }
    names
}

/// The picker of a scene's or a track's groove: from above, off, or a groove by name, opening on the current choice.
pub fn groove_asked(app: &App, title: &str, above: &str, current: Option<&Data>) -> Question {
    let names = sorted_names(&groove_names(app));
    let mut options = vec![above.to_string(), labels::MSG_GROOVE_OFF_OPTION.to_string()];
    options.extend(names.iter().cloned());
    let mut choices = vec![FROM_ABOVE.to_string(), GROOVE_OFF.to_string()];
    choices.extend(names);
    let current = match current {
        Some(Data::Bool(false)) => GROOVE_OFF,
        Some(Data::Text(name)) => name.as_str(),
        _ => FROM_ABOVE,
    };
    Question::choice_on(title, options, choices, current)
}

/// The groove choice a groove picker's answer stores: None from above, false off, or the groove's name.
pub fn groove_answer(chosen: &str) -> Option<Data> {
    match chosen {
        FROM_ABOVE => None,
        GROOVE_OFF => Some(Data::Bool(false)),
        name => Some(Data::text(name)),
    }
}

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
