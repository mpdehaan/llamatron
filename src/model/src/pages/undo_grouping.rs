// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Which undo step a person's edit of a cell of a drawing belongs to.

/// The undo step an edit of a cell belongs to: one of its own; the one of the steps of `[` and `]` made on the cell until
/// the cursor leaves it; or the one of the number typed on the cell, by its digits so far.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum UndoGrouping {
    #[default]
    Single,
    Steps,
    Digits(String),
}
