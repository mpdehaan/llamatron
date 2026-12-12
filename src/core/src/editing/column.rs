// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A column of a page: an optional heading and groups of rows, a gap between each group and the next, its size the
//! front end's.

use crate::editing::row::SettingRow;

/// A column: its heading, where it has one, and its groups of rows, top to bottom.
pub(crate) struct Column<O, C> {
    pub(crate) heading: Option<String>,
    pub(crate) groups: Vec<Vec<SettingRow<O, C>>>,
}

impl<O, C> Column<O, C> {
    /// A column with no heading and one group of rows.
    #[cfg(test)]
    pub(crate) fn of_rows(rows: Vec<SettingRow<O, C>>) -> Column<O, C> {
        Column { heading: None, groups: vec![rows] }
    }

    /// Every row of the column, its groups in order.
    pub(crate) fn rows(&self) -> impl Iterator<Item = &SettingRow<O, C>> {
        self.groups.iter().flatten()
    }
}
