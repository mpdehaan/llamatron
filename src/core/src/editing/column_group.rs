// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A band of a tab: columns side by side across the page. A tab's bands stack top to bottom, a gap between each.

use crate::editing::column::Column;

/// A band: its columns, left to right, and whether a page starts a new row of columns with it, under the row before,
/// where else it stands on the row before.
pub(crate) struct ColumnGroup<O, C> {
    pub(crate) columns: Vec<Column<O, C>>,
    pub(crate) is_row_start: bool,
}
