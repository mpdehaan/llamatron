// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Why the program could not start as it was asked to: the text a person reads.

use llamatron_document::error::DocumentError;

/// Why the set the program starts on did not open, or the launch asked for was refused, as the text a person reads.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SessionError {
    message: String,
}

impl SessionError {
    pub fn new(message: String) -> SessionError {
        SessionError { message }
    }

    /// The error's text, taken out of it.
    pub fn into_message(self) -> String {
        self.message
    }
}

impl From<DocumentError> for SessionError {
    /// A new set that could not be made.
    fn from(error: DocumentError) -> SessionError {
        SessionError::new(error.into_message())
    }
}
