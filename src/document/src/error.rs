// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Why the open set or the global settings could not be read, saved or made: the text a person reads.

use llamatron_model::objects::setlist::SongFileError;

/// Why a set's or the global settings' file could not be read or written, as the text a person reads.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DocumentError {
    message: String,
}

impl DocumentError {
    pub fn new(message: String) -> DocumentError {
        DocumentError { message }
    }

    /// The error's text, taken out of it.
    pub fn into_message(self) -> String {
        self.message
    }
}

impl std::fmt::Display for DocumentError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.message)
    }
}

impl From<std::io::Error> for DocumentError {
    /// A file the system could not read or write, as the system says it.
    fn from(error: std::io::Error) -> DocumentError {
        DocumentError::new(error.to_string())
    }
}

impl From<SongFileError> for DocumentError {
    /// A file whose settings are refused, with where.
    fn from(error: SongFileError) -> DocumentError {
        DocumentError::new(error.message)
    }
}
