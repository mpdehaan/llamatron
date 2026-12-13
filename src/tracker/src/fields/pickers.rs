// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Questions that let someone pick a name, a groove or a described choice.

use llamatron_core::data::Data;
use llamatron_engine::groove::FACTORY_GROOVES;
use llamatron_model::file::constants::file_format::SetSectionWords;
use llamatron_session::document::settings::sorted_names;

use crate::fields::question::Question;
use crate::prelude::*;
use crate::screen::text::{cell_width, padded};

/// The answer for a picker's first row, which removes the setting.
pub(crate) const FROM_ABOVE: &str = "";

/// Not a name that a groove can have.
const GROOVE_OFF: &str = "\0off";

pub(crate) fn groove_names(app: &App) -> Vec<String> {
    let mut names = Vec::new();
    for (name, _, _) in FACTORY_GROOVES {
        names.push(name.to_string());
    }
    for (name, _) in app.session.document.setlist().items(SetSectionWords::GROOVES) {
        names.push(name.clone());
    }
    names
}

pub(crate) fn groove_question(
    app: &App,
    title: &str,
    above: &str,
    current: Option<&Data>,
) -> Question {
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
    Question::choice_starting_at(title, options, choices, current)
}

pub(crate) fn groove_answer(chosen: &str) -> Option<Data> {
    match chosen {
        FROM_ABOVE => None,
        GROOVE_OFF => Some(Data::Bool(false)),
        name => Some(Data::text(name)),
    }
}

pub(crate) fn name_or_above_question(
    title: &str,
    above: &str,
    names: Vec<String>,
    current: Option<&str>,
) -> Question {
    let mut options = vec![above.to_string()];
    options.extend(names.iter().cloned());
    let mut choices = vec![FROM_ABOVE.to_string()];
    choices.extend(names);
    Question::choice_starting_at(title, options, choices, current.unwrap_or(FROM_ABOVE))
}

pub(crate) fn name_question(title: &str, names: Vec<String>, current: Option<&str>) -> Question {
    let first = names.first().cloned().unwrap_or_default();
    Question::choice_starting_at(title, names.clone(), names, current.unwrap_or(&first))
}

pub(crate) fn align_descriptions(rows: &[(String, String)]) -> Vec<String> {
    let widest = rows.iter().map(|(name, _)| cell_width(name)).max().unwrap_or(0);
    rows.iter().map(|row| described_line(row, widest)).collect()
}

fn described_line((name, description): &(String, String), width: usize) -> String {
    let padded = padded(name, width);
    let line = named(
        marks::MSG_COLUMN_LINE,
        &[(fill::NAME, padded.as_str().into()), (fill::DESCRIPTION, description.as_str().into())],
    );
    line.trim_end().to_string()
}
