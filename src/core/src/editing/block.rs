// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A block of a tab, as the object it shows declares it: the rows at its head that choose what it holds, the chosen
//! thing's own columns between them, and the rows at its foot, which show only while something is chosen.

use crate::editing::setting::SettingId;

/// A block's rows at its head and at its foot, by their settings.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TabBlock {
    head: Vec<SettingId>,
    foot: Vec<SettingId>,
}

impl TabBlock {
    pub fn new(head: Vec<SettingId>, foot: Vec<SettingId>) -> TabBlock {
        TabBlock { head, foot }
    }

    /// The settings of the rows at its head, which choose what it holds.
    pub fn head(&self) -> &[SettingId] {
        &self.head
    }

    /// The settings of the rows at its foot, under the chosen thing's columns.
    pub fn foot(&self) -> &[SettingId] {
        &self.foot
    }
}
