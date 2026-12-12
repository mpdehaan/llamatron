// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A rename followed through the set: the section of the item renamed and its old and new names, and what several kinds
//! of object share in following it. Each object follows a rename through its own settings, in its own file.

use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings;
use llamatron_core::editing::kind::ValueKind;
use llamatron_core::editing::setting_declaration::SettingDeclaration;

use crate::file::constants::file_format::{FileLayout, SetSectionWords};
use crate::kinds::checked::CheckedDataKind;
use crate::objects::generators::constants::generators;
use crate::schema::tables::generator_registry::GENERATOR_REGISTRY;

/// The settings that name a track, by the generator's kind, as a built-in generator's data holds them.
const TRACK_NAMING_SETTINGS: [(&str, &[&str]); 3] = [
    (generators::ACCOMPANIMENT, &[generators::CHORDS_FROM]),
    (generators::CHORDS, &[generators::CHORDS_FROM]),
    (generators::MUSICIAN, &[generators::CHORDS_FROM, generators::TUNE_FROM]),
];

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

    /// Whether the item renamed is a generator or a chain, which lists of generators name.
    pub(crate) fn is_of_generators(&self) -> bool {
        self.section == SetSectionWords::CHAINS
            || GENERATOR_REGISTRY.iter().any(|entry| entry.section == self.section)
    }

    /// The kind a chain's step names the item renamed by: its generator kind's name, or chain.
    pub(crate) fn step_kind(&self) -> Option<&'static str> {
        step_kind(self.section)
    }

    /// Follows the rename through one setting of an object that names items, where the object holds a value.
    pub(crate) fn follow_in<O: HasSettings, K: ValueKind>(
        &self,
        object: &mut O,
        setting: &SettingDeclaration<K>,
    ) where
        K::Value: NamesItems,
    {
        // The new name is one its section took, so the setting takes it as it took the old one.
        let _ = object.change(setting, |value| value.renamed(self));
    }

    /// Renames a value of a built-in generator's data where it is the old name, or each of a list's items that is.
    fn follow_in_value(&self, value: &mut Data) {
        match value {
            Data::Text(text) if text == self.old => *text = self.new.to_string(),
            Data::List(items) => {
                for item in items.iter_mut() {
                    if item.as_str() == Some(self.old) {
                        *item = Data::text(self.new);
                    }
                }
            }
            _ => {}
        }
    }

    /// Renames a step of a chain or of the generators' order, a mapping of a kind to a name.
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

    /// Follows the rename of a track through a built-in generator's settings that name a track, by its kind.
    fn follow_in_generator(&self, kind: &str, settings: &mut Data) {
        let Some((_, names)) = TRACK_NAMING_SETTINGS.iter().find(|(each, _)| *each == kind) else {
            return;
        };
        let Data::Map(pairs) = settings else {
            return;
        };
        for (key, value) in pairs.iter_mut() {
            if key.as_str().is_some_and(|key| names.contains(&key)) {
                self.follow_in_value(value);
            }
        }
    }

    /// Follows the rename of a track through a track's or a clip's built-in generators.
    pub(crate) fn follow_in_built_ins<O: HasSettings>(
        &self,
        object: &mut O,
        built_ins: &SettingDeclaration<CheckedDataKind>,
    ) {
        // Built-in generators' data the setting took stays data it takes, a name changed in it.
        let _ = object.change(built_ins, |built_ins| self.built_ins_renamed(built_ins));
    }

    /// Built-in generators' data, each setting naming the track renamed changed to its new name.
    fn built_ins_renamed(&self, mut built_ins: Data) -> Data {
        let Data::Map(kinds) = &mut built_ins else {
            return built_ins;
        };
        for (kind, settings) in kinds.iter_mut() {
            if let Some(kind) = kind.as_str() {
                self.follow_in_generator(kind, settings);
            }
        }
        built_ins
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

/// The kind a chain's step names an item of a section by: its generator kind's name, or chain; None for a section whose
/// items no chain names.
pub(crate) fn step_kind(section: &str) -> Option<&'static str> {
    if section == SetSectionWords::CHAINS {
        return Some(FileLayout::CHAIN);
    }
    GENERATOR_REGISTRY.iter().find(|entry| entry.section == section).map(|entry| entry.name)
}

/// Renames the key of a list of items by name, keeping its place.
pub(crate) fn rename_named<T>(items: &mut [(String, T)], old: &str, new: &str) {
    if let Some(pair) = items.iter_mut().find(|(name, _)| name == old) {
        pair.0 = new.to_string();
    }
}
