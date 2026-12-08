// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Finds the limits of a generator's settings, and writes their values as text.

use llamatron_model::file::data::Data;
use llamatron_model::objects::generators::field::GeneratorField;
use llamatron_model::objects::generators::generator_setting_table;
use llamatron_model::schema::tables::limits::{MAX_OCTAVE, MIN_OCTAVE};
use llamatron_model::schema::tables::settings::{Described, Plain};

pub(super) fn plain_text(value: &Plain) -> String {
    match value {
        Plain::Text(text) => text.to_string(),
        Plain::Whole(whole) => whole.to_string(),
        Plain::Flag(flag) => flag.to_string(),
        _ => String::new(),
    }
}

/// The lowest and highest octave a Chords voicing's end may take, by the generator's table.
pub(crate) fn octave_limits(kind: &str, field: GeneratorField) -> (i64, i64) {
    let table = generator_setting_table(kind).unwrap_or(&[]);
    match field.described_in(table).copied() {
        Some(Described::WholeNumber { lowest, highest, .. }) => {
            (lowest.unwrap_or(MIN_OCTAVE), highest.unwrap_or(MAX_OCTAVE))
        }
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
