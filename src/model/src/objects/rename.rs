// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A rename followed through the set: the section of the item renamed and its old and new names, and what several kinds
//! of object share in following it. Each object follows a rename through its own settings, in its own file.

use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings;
use llamatron_core::editing::kind::ValueKind;
use llamatron_core::editing::setting::Setting;
use llamatron_core::editing::value_error::ValueError;

use crate::objects::generators::registry::GENERATOR_REGISTRY;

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

    /// Whether the item renamed is a generator, which lists of generators name.
    pub(crate) fn is_of_generators(&self) -> bool {
        GENERATOR_REGISTRY.iter().any(|entry| entry.section == self.section)
    }

    /// The kind the Generators page's order names the item renamed by: its generator kind's name.
    pub(crate) fn step_kind(&self) -> Option<&'static str> {
        step_kind(self.section)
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

    /// Renames a step of the generators' order, a mapping of a kind to a name.
    pub(crate) fn follow_in_step(&self, step: &mut Data, kind: &str) {
        let Data::Map(pairs) = step else {
            return;
        };
        for (each, name) in pairs.iter_mut() {
            if each.as_str() == Some(kind) && name.as_str() == Some(self.old) {
                *name = Data::text(self.new);
            }
        }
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

/// The kind the Generators page's order names an item of a section by: its generator kind's name; None for a section
/// that holds no generators.
pub(crate) fn step_kind(section: &str) -> Option<&'static str> {
    GENERATOR_REGISTRY.iter().find(|entry| entry.section == section).map(|entry| entry.name)
}

/// Renames the key of a list of items by name, keeping its place.
pub(crate) fn rename_named<T>(items: &mut [(String, T)], old: &str, new: &str) {
    if let Some(pair) = items.iter_mut().find(|(name, _)| name == old) {
        pair.0 = new.to_string();
    }
}
