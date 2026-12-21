// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Why the program did not do what its command line asked: the text a person reads in the terminal.

use llamatron_exporters::error::ExportError;
use llamatron_session::error::SessionError;

/// Why the command line was refused, the window did not open, or an export it asked for was not written, as the text a
/// person reads.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UiError {
    message: String,
}

impl UiError {
    pub fn new(message: String) -> UiError {
        UiError { message }
    }
}

impl std::fmt::Display for UiError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.message)
    }
}

impl From<SessionError> for UiError {
    /// The set that did not open, or the launch refused.
    fn from(error: SessionError) -> UiError {
        UiError::new(error.into_message())
    }
}

impl From<ExportError> for UiError {
    /// The export that was not written.
    fn from(error: ExportError) -> UiError {
        UiError::new(error.into_message())
    }
}
