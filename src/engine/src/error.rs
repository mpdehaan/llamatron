// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What can stop a render: a set the program refuses to play, with the reason.

use std::fmt::Display;

use llamatron_strings::{named, TemplateValue};

#[derive(Clone, Debug, PartialEq)]
pub enum RenderError {
    Refused(String),
}

pub type Rendered<T> = Result<T, RenderError>;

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
