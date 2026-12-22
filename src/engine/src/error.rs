// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What can stop a render: a set the program refuses to play, with the reason.

use std::fmt::Display;

use llamatron_model::objects::setlist::shown::note_error_text;
use llamatron_model::objects::setlist::{Setlist, SongFileError};
use llamatron_model::values::note::NoteError;
use llamatron_strings::{named, TemplateValue};

use crate::sound::NoteRangeError;

#[derive(Clone, Debug, PartialEq)]
pub enum RenderError {
    Refused(String),
}

pub type Rendered<T> = Result<T, RenderError>;

impl Display for RenderError {
    /// The refusal's reason, as a person reads it.
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            RenderError::Refused(problem) => formatter.write_str(problem),
        }
    }
}

impl RenderError {
    /// A note that cannot be made refuses the render, saying why, the note named as the set shows it.
    pub(crate) fn from_note_error(setlist: &Setlist, error: NoteError) -> RenderError {
        RenderError::Refused(note_error_text(setlist, error))
    }
}

impl From<NoteRangeError> for RenderError {
    /// A note out of range refuses the render, saying why.
    fn from(problem: NoteRangeError) -> RenderError {
        RenderError::Refused(problem.0)
    }
}

impl From<SongFileError> for RenderError {
    /// A set the file's rules refuse is refused, saying why.
    fn from(problem: SongFileError) -> RenderError {
        RenderError::Refused(problem.message)
    }
}

/// A refused render saying why: an error's template filled with what it names, each value written as it shows
/// itself. The values are taken by reference and written here, out of line and marked cold, so that a refusal on a
/// per-note path leaves that path as small, and as fast, as it is without one.
#[cold]
#[inline(never)]
pub(crate) fn refused(template: &str, fields: &[(&str, &dyn Display)]) -> RenderError {
    let mut values: Vec<(&str, TemplateValue)> = Vec::new();
    for (name, shown) in fields {
        values.push((name, TemplateValue::Text(shown.to_string())));
    }
    RenderError::Refused(named(template, &values))
}
