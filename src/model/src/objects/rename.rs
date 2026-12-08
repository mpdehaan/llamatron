// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A rename followed through the set: the section of the item renamed and its old and new names, and what several kinds
//! of object share in following it. Each object follows a rename through its own settings, in its own file.

use llamatron_names::file_format::{FileLayout, Section};
use llamatron_names::{generator_names, spec};

use crate::file::data::Data;
use crate::schema::tables::generator_registry::GENERATOR_REGISTRY;

/// The settings of the generators that name a track, by the generator's kind.
const TRACK_NAMING_SETTINGS: [(&str, &[&str]); 4] = [
    (
        generator_names::ACCOMPANIMENT,
        &[generator_names::CHORDS_FROM],
    ),
    (generator_names::CHORDS, &[generator_names::CHORDS_FROM]),
    (generator_names::HOCKET, &[spec::SOURCE]),
    (
        generator_names::MUSICIAN,
        &[generator_names::CHORDS_FROM, generator_names::TUNE_FROM],
    ),
];

/// An item renamed: its section, and its old and new names.
#[derive(Clone, Copy, Debug)]
pub struct Rename<'r> {
    pub section: &'r str,
    pub old: &'r str,
    pub new: &'r str,
}

impl Rename<'_> {
    /// Whether the item renamed belongs to a section.
    pub(crate) fn is_in(&self, section: &str) -> bool {
        self.section == section
    }

    /// Whether the item renamed is a generator or a chain, which lists of generators name.
    pub(crate) fn is_of_generators(&self) -> bool {
        self.section == Section::CHAINS
            || GENERATOR_REGISTRY
                .iter()
                .any(|entry| entry.section == self.section)
    }

    /// The kind a chain's step names the item renamed by: its generator kind's name, or chain.
    pub(crate) fn step_kind(&self) -> Option<&'static str> {
        step_kind(self.section)
    }

    /// Renames a value where it is the old name, or each of a list's items that is.
    pub(crate) fn follow_in(&self, value: &mut Data) {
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

    /// Follows the rename of a track through a generator's settings that name a track, by the generator's kind.
    pub(crate) fn follow_in_generator(&self, kind: &str, settings: &mut Data) {
        let Some((_, names)) = TRACK_NAMING_SETTINGS.iter().find(|(each, _)| *each == kind) else {
            return;
        };
        let Data::Map(pairs) = settings else {
            return;
        };
        for (key, value) in pairs.iter_mut() {
            if key.as_str().is_some_and(|key| names.contains(&key)) {
                self.follow_in(value);
            }
        }
    }

    /// Follows the rename of a track through a track's, a scene's or a clip's built-in generators.
    pub(crate) fn follow_in_built_ins(&self, built_ins: &mut Data) {
        let Data::Map(kinds) = built_ins else {
            return;
        };
        for (kind, settings) in kinds.iter_mut() {
            if let Some(kind) = kind.as_str() {
                self.follow_in_generator(kind, settings);
            }
        }
    }
}

/// The kind a chain's step names an item of a section by: its generator kind's name, or chain; None for a section whose
/// items no chain names.
pub(crate) fn step_kind(section: &str) -> Option<&'static str> {
    if section == Section::CHAINS {
        return Some(FileLayout::CHAIN);
    }
    GENERATOR_REGISTRY
        .iter()
        .find(|entry| entry.section == section)
        .map(|entry| entry.name)
}

/// Renames the key of a list of items by name, keeping its place.
pub(crate) fn rename_named<T>(items: &mut [(String, T)], old: &str, new: &str) {
    if let Some(pair) = items.iter_mut().find(|(name, _)| name == old) {
        pair.0 = new.to_string();
    }
}
