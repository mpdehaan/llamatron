// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The factory grooves every set has, and a groove the set names, a factory one or the set's own, with its cells as
//! written.

use std::borrow::Cow;

use llamatron_core::editing::described::HasSettings as _;
use llamatron_math::Rational;

use crate::objects::generators::constants::generators;
use crate::objects::groove::{Groove, CELLS, CELL_LENGTH};
use crate::objects::setlist::Setlist;

/// How many cells a factory groove has.
const FACTORY_CELLS: usize = 16;

/// A factory groove: its name, its cells as percentages of its cell's length, and its cell's length.
pub type FactoryGroove = (&'static str, [i64; FACTORY_CELLS], (i128, i128));

/// The factory grooves every set has.
pub const FACTORY_GROOVES: &[FactoryGroove] = &[
    (generators::NONE, [0; 16], (1, 16)),
    ("swing 54", [0, 8, 0, 8, 0, 8, 0, 8, 0, 8, 0, 8, 0, 8, 0, 8], (1, 16)),
    ("swing 58", [0, 16, 0, 16, 0, 16, 0, 16, 0, 16, 0, 16, 0, 16, 0, 16], (1, 16)),
    ("swing 62", [0, 24, 0, 24, 0, 24, 0, 24, 0, 24, 0, 24, 0, 24, 0, 24], (1, 16)),
    ("swing 66", [0, 32, 0, 32, 0, 32, 0, 32, 0, 32, 0, 32, 0, 32, 0, 32], (1, 16)),
    ("8th swing 58", [0, 16, 0, 16, 0, 16, 0, 16, 0, 16, 0, 16, 0, 16, 0, 16], (1, 8)),
    ("8th swing 66", [0, 32, 0, 32, 0, 32, 0, 32, 0, 32, 0, 32, 0, 32, 0, 32], (1, 8)),
    (generators::PUSH, [0, -16, 0, -16, 0, -16, 0, -16, 0, -16, 0, -16, 0, -16, 0, -16], (1, 16)),
];

pub fn is_factory_groove(name: &str) -> bool {
    FACTORY_GROOVES.iter().any(|(found, _, _)| *found == name)
}

/// A groove's cells, a factory one's or the set's, and how long each is, as written; none and the default length for a
/// name the set has no groove by.
pub fn groove_cells(setlist: &Setlist, name: &str) -> (Vec<Option<i64>>, String) {
    let Some(groove) = named_groove(setlist, name) else {
        return (Vec::new(), CELL_LENGTH.default_value().to_string());
    };
    (groove.get(&CELLS).into_iter().map(Some).collect(), groove.get(&CELL_LENGTH).to_string())
}

/// The groove the set names: its own, or a factory groove, which cannot be changed; none where it names none.
pub fn named_groove<'a>(setlist: &'a Setlist, name: &str) -> Option<Cow<'a, Groove>> {
    if let Some(groove) = setlist.groove(name) {
        return Some(Cow::Borrowed(groove));
    }
    let (_, cells, (numerator, denominator)) =
        FACTORY_GROOVES.iter().find(|(found, _, _)| *found == name)?;
    let groove = Groove::of_cells(cells, Rational::new(*numerator, *denominator)).ok()?;
    Some(Cow::Owned(Groove { is_factory: true, ..groove }))
}
