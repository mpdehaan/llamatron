// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A rename followed through the set: the section of the item renamed and its old and new names, and what several kinds
//! of object share in following it. Each object follows a rename through its own settings, in its own file.

use llamatron_core::editing::described::HasSettings;
use llamatron_core::editing::kind::ValueKind;
use llamatron_core::editing::setting::Setting;
use llamatron_core::editing::value_error::ValueError;

/// An item renamed: its section, and its old and new names.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Rename<'r> {
    pub(crate) section: &'r str,
    pub(crate) old: &'r str,
    pub(crate) new: &'r str,
}

impl Rename<'_> {
    /// Whether the item renamed belongs to a section.
    pub(crate) fn is_in(&self, section: &str) -> bool {
        self.section == section
    }

    /// Follows the rename through one setting of an object that names items, where the object holds a value.
    pub(crate) fn follow_in<O: HasSettings, K: ValueKind>(
        &self,
        object: &mut O,
        setting: &Setting<K>,
    ) -> Result<(), ValueError>
    where
        K::Value: NamesItems,
    {
        object.change(setting, |value| value.renamed(self))
    }
}

/// A setting's value that names items, which a rename follows.
pub(crate) trait NamesItems: Sized {
    /// The value, each name of the item renamed changed to its new name.
    fn renamed(self, rename: &Rename<'_>) -> Self;
}

impl NamesItems for String {
    fn renamed(self, rename: &Rename<'_>) -> String {
        if self == rename.old {
            rename.new.to_string()
        } else {
            self
        }
    }
}

impl NamesItems for Vec<String> {
    fn renamed(self, rename: &Rename<'_>) -> Vec<String> {
        self.into_iter().map(|name| name.renamed(rename)).collect()
    }
}

/// Renames the key of a list of items by name, keeping its place.
pub(crate) fn rename_named<T>(items: &mut [(String, T)], old: &str, new: &str) {
    if let Some(pair) = items.iter_mut().find(|(name, _)| name == old) {
        pair.0 = new.to_string();
    }
}
