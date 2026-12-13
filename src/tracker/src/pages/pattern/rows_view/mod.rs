// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The keys of a pattern's steps view, and the edits and questions they make of its rows.

mod edits;
mod keys;
mod statements;

use llamatron_session::pattern_page::rows::RowsViewInputs;

pub(crate) use self::edits::{RowEdit, RowQuestion};
pub(crate) use self::keys::RowKeyPress;
pub(crate) use self::statements::StatementQuestion;

const DIGIT_KEYS: [&str; 9] = ["1", "2", "3", "4", "5", "6", "7", "8", "9"];
const DRUM_GRAB_NOTE: &str = "C";

/// A pattern's rows, as the steps view's keys read and change them.
pub(crate) struct RowKeys<'a> {
    pub(crate) rows: RowsViewInputs<'a>,
}

#[cfg(test)]
mod tests;
