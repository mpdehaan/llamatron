// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A tab of a page: its column groups, top to bottom.

use crate::editing::column_group::ColumnGroup;
use crate::editing::described::ObjectSetting;

/// A tab: its column groups.
pub struct Tab<O, C> {
    pub(crate) column_groups: Vec<ColumnGroup<O, C>>,
}

impl<O, C> Tab<O, C> {
    /// Every setting of the tab, column group by column group, each group's columns left to right.
    pub(crate) fn settings(&self) -> impl Iterator<Item = &ObjectSetting<O, C>> {
        self.column_groups
            .iter()
            .flat_map(|band| band.columns.iter())
            .flat_map(|column| column.settings())
    }
}
