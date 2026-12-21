// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Why an object refused a value a setter was given: the text a person reads.

use llamatron_strings::errors;

use crate::data::Data;

/// Why an object refused a value, as the text a person reads.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ValueError {
    message: String,
}

impl ValueError {
    pub fn new(message: String) -> ValueError {
        ValueError { message }
    }

    /// The refusal of a value of another kind than the setting holds, or for a setting the object has not, which a
    /// front end never sends.
    pub fn wrong_kind() -> ValueError {
        ValueError::new(errors::ERR_WRONG_KIND_OF_VALUE.to_string())
    }

    /// The refusal's text, taken out of it.
    pub fn into_message(self) -> String {
        self.message
    }
}

impl std::fmt::Display for ValueError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.message)
    }
}

/// A value refused, and the value nearest it the setting takes, which a file's reading puts in its place; None where
/// the setting is best left out.
#[derive(Clone, Debug, PartialEq)]
pub struct NearestValueError {
    pub error: ValueError,
    pub nearest: Option<Data>,
}

impl NearestValueError {
    /// A refusal, as the text a person reads, with no value near enough to put in its place.
    pub fn new(message: String) -> NearestValueError {
        NearestValueError::without_nearest(ValueError::new(message))
    }

    /// A refusal with no value near enough to put in its place.
    pub fn without_nearest(error: ValueError) -> NearestValueError {
        NearestValueError { error, nearest: None }
    }
}

impl From<NearestValueError> for ValueError {
    /// The refusal, whatever value is nearest.
    fn from(problem: NearestValueError) -> ValueError {
        problem.error
    }
}

impl From<ValueError> for NearestValueError {
    /// A refusal with no value near enough to put in its place.
    fn from(error: ValueError) -> NearestValueError {
        NearestValueError::without_nearest(error)
    }
}
