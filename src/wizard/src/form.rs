// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A song's form: its sections in order, each a kind of section and its length in bars (WIZ-57). A subgenre lists
//! the forms its songs take; a person may change, add, copy, move and remove sections.

use crate::chart::Part;

/// The fewest and the most bars a person may give a section.
pub const FEWEST_BARS: usize = 1;
pub const MOST_BARS: usize = 64;

/// One section of a form.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FormSection {
    pub part: Part,
    pub bars: usize,
}

/// A form as a subgenre's file lists it.
pub type Form = &'static [FormSection];

/// A section of a kind and a length, as a subgenre's file writes it.
pub const fn section(part: Part, bars: usize) -> FormSection {
    FormSection { part, bars }
}
