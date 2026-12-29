// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Why an export could not be written: the text a person reads.

use std::path::Path;

use llamatron_document::error::DocumentError;
use llamatron_engine::error::RenderError;
use llamatron_playback::error::PlaybackError;

/// Why an export could not be written, as the text a person reads.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExportError {
    message: String,
}

impl ExportError {
    pub fn new(message: String) -> ExportError {
        ExportError { message }
    }

    /// A file or folder the system could not write, by its path and as the system says it.
    pub(crate) fn of_file(path: &Path, problem: &std::io::Error) -> ExportError {
        ExportError::new(format!("{}: {problem}", path.display()))
    }

    /// The error's text, taken out of it.
    pub fn into_message(self) -> String {
        self.message
    }
}

impl From<std::io::Error> for ExportError {
    /// An export whose thread the system could not start, as the system says it.
    fn from(problem: std::io::Error) -> ExportError {
        ExportError::new(problem.to_string())
    }
}

impl From<RenderError> for ExportError {
    /// A song that cannot be played into clips, said as its refusal says it.
    fn from(error: RenderError) -> ExportError {
        ExportError::new(error.to_string())
    }
}

impl From<DocumentError> for ExportError {
    /// A set that could not be opened.
    fn from(error: DocumentError) -> ExportError {
        ExportError::new(error.into_message())
    }
}

impl From<PlaybackError> for ExportError {
    /// A song that could not be played offline.
    fn from(error: PlaybackError) -> ExportError {
        ExportError::new(error.into_message())
    }
}
