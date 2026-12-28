// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A block of a tab, as the object it shows declares it: its heading, the setting that chooses the type of what it
//! contains, the chosen thing's own columns, and the rows at its foot, which show only while something is chosen.

use crate::editing::setting::SettingId;

/// A block's heading, the setting of its type, and its rows at its foot, by their settings.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TabBlock {
    heading: &'static str,
    type_setting: SettingId,
    foot: Vec<SettingId>,
}

impl TabBlock {
    /// A block under a heading, which is filled with the block's number where it is one item of a numbered list, such
    /// as "Mod 2".
    pub fn new(heading: &'static str, type_setting: SettingId, foot: Vec<SettingId>) -> TabBlock {
        TabBlock { heading, type_setting, foot }
    }

    /// The block's heading, its number not yet filled in.
    pub fn heading(&self) -> &'static str {
        self.heading
    }

    /// The setting that chooses the type of what it contains.
    pub fn type_setting(&self) -> SettingId {
        self.type_setting
    }

    /// The settings of the rows at its foot, under the chosen thing's columns.
    pub fn foot(&self) -> &[SettingId] {
        &self.foot
    }
}
