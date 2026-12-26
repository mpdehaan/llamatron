// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The settings of a groove, each declared once, and where they stand in the file's order: its cells and how long each
//! is.

use llamatron_core::editing::described::{ObjectLayout, ObjectSetting};
use llamatron_core::editing::kind::ValueKind;
use llamatron_core::editing::kinds::listed_rational::ListedRationalKind;
use llamatron_core::editing::kinds::whole_list::WholeListKind;
use llamatron_core::editing::plain::PlainValue;
use llamatron_core::editing::setting::Setting;
use llamatron_math::Rational;
use llamatron_strings::{errors, labels, legends, messages};

use crate::file::constants::file_format::GrooveWords;
use crate::objects::groove::Groove;

/// The most a groove's cell is pulled early, as a percent.
const MIN_GROOVE_AMOUNT: i64 = -50;
/// The most a groove's cell is pushed late, as a percent.
pub const MAX_GROOVE_AMOUNT: i64 = 50;
/// The fewest cells a groove has.
pub const MIN_GROOVE_CELLS: i64 = 1;
/// The most cells a groove has.
pub const MAX_GROOVE_CELLS: i64 = 32;

/// How long a groove's cell is where the groove leaves it out.
const DEFAULT_CELL_LENGTH: Rational = Rational::from_lowest_terms(1, 16);

/// The lengths a groove's cell may be, in whole notes, shortest first.
const CELL_LENGTHS: [Rational; 4] = [
    Rational::from_lowest_terms(1, 32),
    DEFAULT_CELL_LENGTH,
    Rational::from_lowest_terms(1, 8),
    Rational::from_lowest_terms(1, 4),
];

/// The lengths a groove's cell may be.
fn cell_length_values() -> &'static [Rational] {
    &CELL_LENGTHS
}

/// The lengths a groove's cell may be, in turn, each as its setting's plain value, as its row's editor steps them.
pub fn cell_lengths() -> Vec<PlainValue> {
    CELL_LENGTHS.iter().map(|length| CELL_LENGTH.kind().to_plain(length)).collect()
}

/// A groove's cells, each moving its step by a share of the cell in percent.
pub static CELLS: Setting<WholeListKind> = Setting::optional(
    GrooveWords::CELLS,
    labels::MSG_AMOUNT_ROW_LABEL,
    WholeListKind::counted(
        (MIN_GROOVE_CELLS as usize, MAX_GROOVE_CELLS as usize),
        MIN_GROOVE_AMOUNT,
        MAX_GROOVE_AMOUNT,
    ),
)
.error_text(errors::ERR_BAD_GROOVE_CELLS);
/// How long a groove's cell is, in whole notes.
pub static CELL_LENGTH: Setting<ListedRationalKind> = Setting::new(
    GrooveWords::CELL_LENGTH,
    legends::MSG_CELL_LENGTH_WHAT,
    ListedRationalKind::shown_by(cell_length_values, |length| length.to_string()),
)
.defaulting_to(DEFAULT_CELL_LENGTH);

/// A groove's settings in the file's order: its cells, then how long each is, each locked on a factory groove.
pub(crate) fn groove_layout() -> ObjectLayout<Groove> {
    ObjectLayout::filed(vec![
        ObjectSetting::of(&CELLS).locked(factory_lock),
        ObjectSetting::of(&CELL_LENGTH).locked(factory_lock),
    ])
}

/// Why a factory groove's setting cannot be changed; none for the set's own.
fn factory_lock(groove: &Groove, _: &()) -> Option<&'static str> {
    groove.is_factory.then_some(messages::MSG_FACTORY_GROOVE_NOTE)
}
