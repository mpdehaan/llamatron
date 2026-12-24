// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A column of a page: what it is under and groups of settings, a gap between each group and the next, its size the
//! front end's.

use crate::editing::described::ObjectSetting;

/// What a column is under: a heading of its own, or that of the place that shows its object, such as the FX slot an
/// effect is in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ColumnHeading {
    Own(String),
    OfPlace,
}

impl ColumnHeading {
    /// The text over the column in a place with a heading.
    pub fn text(&self, of_place: &str) -> String {
        match self {
            ColumnHeading::Own(text) => text.clone(),
            ColumnHeading::OfPlace => of_place.to_string(),
        }
    }
}

/// A column: its heading, none over the settings a tab shows above its columns, and its groups of settings, top to
/// bottom.
pub(crate) struct Column<O, C> {
    pub(crate) heading: Option<ColumnHeading>,
    pub(crate) groups: Vec<Vec<ObjectSetting<O, C>>>,
}

impl<O, C> Column<O, C> {
    /// Every setting of the column, its groups in order.
    pub(crate) fn settings(&self) -> impl Iterator<Item = &ObjectSetting<O, C>> {
        self.groups.iter().flatten()
    }
}
