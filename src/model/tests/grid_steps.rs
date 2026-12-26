// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The first step of a test set's pattern on the Grid: its rows written as a key on the Grid writes them, the rows
//! read, and an act on one of its cells.

use std::collections::BTreeSet;

use llamatron_core::editing::refused::Refused;
use llamatron_model::addresses::scope::ReadScope;
use llamatron_model::commands::operation::Target;
use llamatron_model::objects::pattern::step_rows::{StepRows, StepWrite, WRITE_STEP};
use llamatron_model::objects::setlist::Setlist;
use llamatron_model::pages::pattern_rows::edits::{RowAct, RowCell, RowEdit, RowInput};
use llamatron_model::pages::pattern_rows::PatternRows;

use crate::operations::{apply, GLOBAL, RIFF, SONG};

/// The step the tests edit.
pub(crate) const STEP: usize = 0;

/// The step's rows written as a key on the Grid writes them.
pub(crate) fn write(set: &mut Setlist, rows: StepRows) -> Result<(), Refused> {
    let target = Target::Step(StepWrite { name: RIFF.to_string(), step: STEP, rows });
    apply(set, &WRITE_STEP, target, Vec::new()).map(drop)
}

/// Something read from the pattern's rows, no section open; none where the set has no such pattern.
pub(crate) fn from_rows<T>(set: &Setlist, read: impl FnOnce(&PatternRows<'_>) -> T) -> Option<T> {
    let open = BTreeSet::new();
    let scope = ReadScope::new(set, &GLOBAL, SONG)?;
    PatternRows::new(scope, (RIFF, None), &open).as_ref().map(read)
}

/// What an act on a row's cell does, with the character of its key.
pub(crate) fn act(
    set: &Setlist,
    row: &str,
    act: RowAct,
    character: Option<char>,
) -> Option<RowEdit> {
    let press = RowInput { act, character, typed: "" };
    from_rows(set, |rows| rows.edit(RowCell { row, step: STEP }, &press))
}
