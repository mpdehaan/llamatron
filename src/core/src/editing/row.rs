// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! How a setting's row is drawn beside others: the line of cells it stands in, and the measure it shows beside its
//! value.

/// How a row works out the measure its format shows beside its value, from its object where it stands.
pub(crate) type Readout<O, C> = fn(&O, &C) -> f64;
/// How a row works out what a person hears at a number of its range, from its object where it stands.
pub(crate) type HeardNumber<O, C> = fn(&O, &C, i64) -> f64;

/// A line of cells a row is drawn in, beside the other rows of its line: the line's label and the shorter one its
/// column shows, each filled with the line's place among its kind's lines, counted from 1, and the width the row's
/// cell takes in the line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CellLine {
    pub label: &'static str,
    pub short_label: &'static str,
    pub place: usize,
    pub width: usize,
}
