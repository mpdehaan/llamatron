// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What a row says where it refuses a value: a line, or a title and lines where the refusal must not be missed, which a
//! front end shows as a dialog.

use crate::editing::value_error::{NearestValueError, ValueError};

/// A row's refusal of a value: under a title where it must not be missed, else a line said in passing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refused {
    pub title: Option<&'static str>,
    pub lines: Vec<String>,
}

impl Refused {
    /// A refusal said in a line, such as a track that cannot be unmuted.
    pub fn said(line: String) -> Refused {
        Refused { title: None, lines: vec![line] }
    }

    /// A refusal that must not be missed, shown under its title, such as a grab that would make a circle.
    pub fn shown(title: &'static str, lines: Vec<String>) -> Refused {
        Refused { title: Some(title), lines }
    }
}

impl From<ValueError> for Refused {
    /// A bad value's error, said in its line.
    fn from(error: ValueError) -> Refused {
        Refused::said(error.into_message())
    }
}

impl From<NearestValueError> for Refused {
    /// A bad value's error, said in its line, whatever value is nearest.
    fn from(problem: NearestValueError) -> Refused {
        Refused::from(problem.error)
    }
}
