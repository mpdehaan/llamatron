// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A column of a page: an optional heading and groups of settings, a gap between each group and the next, its size the
//! front end's.

use crate::editing::described::ObjectSetting;

/// A column: its heading, where it has one, and its groups of settings, top to bottom.
pub(crate) struct Column<O, C> {
    pub(crate) heading: Option<String>,
    pub(crate) groups: Vec<Vec<ObjectSetting<O, C>>>,
}

impl<O, C> Column<O, C> {
    /// Every setting of the column, its groups in order.
    pub(crate) fn settings(&self) -> impl Iterator<Item = &ObjectSetting<O, C>> {
        self.groups.iter().flatten()
    }
}
