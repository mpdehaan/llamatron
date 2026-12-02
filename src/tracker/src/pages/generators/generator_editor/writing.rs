// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What a generator's setting takes: its limits and its choices, and a value as text.

use llamatron_model::file::data::Data;
use llamatron_model::objects::named::generator_setting_table;
use llamatron_model::schema::tables::limits::{MAX_OCTAVE, MIN_OCTAVE};
use llamatron_model::schema::tables::settings::{Described, Plain};
use llamatron_model::values::tables::note::ROOT_NAMES;
use llamatron_names::file_format;

use crate::document::settings::sorted_names;
use crate::page_core::app::App;

pub(super) fn plain_text(value: &Plain) -> String {
    match value {
        Plain::Text(text) => text.to_string(),
        Plain::Whole(whole) => whole.to_string(),
        Plain::Flag(flag) => flag.to_string(),
        _ => String::new(),
    }
}

/// The lowest and highest number a generator's setting may hold, as its table of settings describes it.
pub(super) fn setting_limits(kind: &str, setting: &str) -> (i64, i64) {
    let table = generator_setting_table(kind).unwrap_or(&[]);
    match table
        .iter()
        .find(|found| found.name == setting)
        .map(|found| found.described)
    {
        Some(Described::WholeNumber {
            lowest, highest, ..
        }) => (lowest.unwrap_or(i64::MIN), highest.unwrap_or(i64::MAX)),
        _ => (i64::MIN, i64::MAX),
    }
}

/// What a drift's scale or root may be, (none) aside: the set's scales by name, or the roots.
pub(super) fn drift_choices(app: &App, setting: &str) -> Vec<String> {
    if setting.ends_with("_scale") {
        let names: Vec<String> = app
            .document
            .get_setlist()
            .items(file_format::Section::SCALES)
            .iter()
            .map(|(name, _)| name.clone())
            .collect();
        return sorted_names(&names);
    }
    ROOT_NAMES.iter().map(|name| name.to_string()).collect()
}

/// The lowest and highest octave a generator's setting may hold, as its table of settings describes it.
pub(crate) fn octave_limits(kind: &str, setting: &str) -> (i64, i64) {
    let table = generator_setting_table(kind).unwrap_or(&[]);
    match table
        .iter()
        .find(|found| found.name == setting)
        .map(|found| found.described)
    {
        Some(Described::WholeNumber {
            lowest, highest, ..
        }) => (lowest.unwrap_or(MIN_OCTAVE), highest.unwrap_or(MAX_OCTAVE)),
        _ => (MIN_OCTAVE, MAX_OCTAVE),
    }
}

pub(super) fn data_text(value: &Data) -> String {
    match value {
        Data::Text(text) => text.clone(),
        Data::Whole(whole) => whole.to_string(),
        Data::Bool(flag) => if *flag { "True" } else { "False" }.to_string(),
        _ => String::new(),
    }
}
