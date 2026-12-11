// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A refusal of a file's data with where in the file it was, and what reading an object of a description table starts
//! with: the file's data with every name the table lacks taken out.

use llamatron_core::data::Data;

use crate::constants::problem_keys;
use crate::schema::tables::settings::Setting;
use crate::schema::validation::InvalidValue;

/// A refusal of a file's data, with where in the file it was.
#[derive(Clone, Debug, PartialEq)]
pub struct SongFileError {
    pub message: String,
}

impl SongFileError {
    /// A value refused at a place in the file.
    pub fn at(place: &str, problem: InvalidValue) -> SongFileError {
        let place = match &problem.within {
            Some(within) => llamatron_strings::named(
                llamatron_strings::errors::ERR_WHERE_IN_ROW,
                &[(problem_keys::WHERE, place.into()), (problem_keys::ROW, within.as_str().into())],
            ),
            None => place.to_string(),
        };
        SongFileError {
            message: llamatron_strings::named(
                llamatron_strings::errors::ERR_AT,
                &[
                    (problem_keys::WHERE, place.into()),
                    (problem_keys::PROBLEM, problem.message.into()),
                ],
            ),
        }
    }

    pub fn plain(message: String) -> SongFileError {
        SongFileError { message }
    }
}

/// A file's data with every name not allowed taken out.
pub fn passed_over(data: &Data, allowed: &dyn Fn(&str) -> bool) -> Data {
    match data {
        Data::Map(pairs) => Data::Map(
            pairs.iter().filter(|(key, _)| key.as_str().is_some_and(allowed)).cloned().collect(),
        ),
        other => other.clone(),
    }
}

/// Whether a name is one of a table's settings.
pub fn in_table(table: &[Setting], name: &str) -> bool {
    table.iter().any(|setting| setting.name == name)
}
