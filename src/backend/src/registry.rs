// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The registries: every component the built-in synths offer is an entry in its kind's registry, the one place it is
//! built from, by the name a spec gives it. A name no registry holds builds nothing rather than falling through to
//! another kind, and the tests walk the registries, so that a component exists for the program only once registered.

use crate::parts::Part;

/// One registered component: the name a spec gives it, the file in its kind's folder that holds it, and how it is built.
pub struct Entry<Build: 'static> {
    pub name: &'static str,
    pub file: &'static str,
    pub build: Build,
}

/// One registered choice of a setting that is no component of its own, such as an LFO's shape or a Mod Matrix source:
/// the name a spec gives it and what it stands for.
pub struct Named<Value: 'static> {
    pub name: &'static str,
    pub value: Value,
}

/// What a registry of choices holds under a name, if any.
pub fn named<Value: Copy>(choices: &'static [Named<Value>], name: &str) -> Option<Value> {
    choices
        .iter()
        .find(|choice| choice.name == name)
        .map(|choice| choice.value)
}

/// What every kind's registry entry answers: the name a spec gives it; its description beside its sound, none for a
/// choice that is no part of its own, such as the empty filter slot or an envelope that is Off; and its name as a
/// picker shows it.
pub trait Registered {
    fn name(&self) -> &'static str;
    fn part(&self) -> Option<&'static Part>;
    fn shown_name(&self) -> &'static str;
}

impl<Build> Registered for Entry<Build> {
    fn name(&self) -> &'static str {
        self.name
    }

    /// A component held as a file has no description of its own.
    fn part(&self) -> Option<&'static Part> {
        None
    }

    fn shown_name(&self) -> &'static str {
        self.name
    }
}

/// The entry a registry holds under a name, if any.
pub fn entry<Kind: Registered>(entries: &'static [Kind], name: &str) -> Option<&'static Kind> {
    entries.iter().find(|entry| entry.name() == name)
}

/// The description of the part a registry holds under a name, where one is registered and has one.
pub fn part<Kind: Registered>(entries: &'static [Kind], name: &str) -> Option<&'static Part> {
    entry(entries, name).and_then(Registered::part)
}

/// Every entry of a registry as a picker offers it, in the registry's order: its name and its name shown.
pub fn offered<Kind: Registered>(entries: &'static [Kind]) -> Vec<(&'static str, &'static str)> {
    entries
        .iter()
        .map(|entry| (entry.name(), entry.shown_name()))
        .collect()
}

/// Every registry with its kind's folder, for the tests that hold each folder's files to its registry.
#[cfg(test)]
use llamatron_names::pairs::lookup;
#[cfg(test)]
use llamatron_names::spec;
#[cfg(test)]
pub fn folders() -> Vec<(&'static str, Vec<&'static str>, &'static [&'static str])> {
    vec![(
        spec::DRUMS,
        crate::drums::REGISTRY
            .iter()
            .map(|entry| entry.file)
            .collect(),
        crate::drums::HELPERS,
    )]
}

/// The names of the parts a registry holds, but those several kinds share, which have a folder of their own.
#[cfg(test)]
fn part_names<Kind: Registered>(entries: &'static [Kind]) -> Vec<&'static str> {
    entries
        .iter()
        .filter_map(Registered::part)
        .map(|part| part.name)
        .filter(|name| {
            crate::parts::synth::SHARED
                .iter()
                .all(|shared| shared.name != *name)
        })
        .collect()
}

/// Every kind of part with the folder that holds its parts, a folder a part, and the names its registry holds.
#[cfg(test)]
fn part_folders() -> Vec<(&'static str, Vec<&'static str>)> {
    use crate::parts::effects;
    use crate::parts::synth::{amp, envelopes, filters, modulators, oscillators};
    vec![
        ("parts/synth/oscillators", part_names(oscillators::REGISTRY)),
        ("parts/synth/filters", part_names(filters::REGISTRY)),
        ("parts/synth/envelopes", part_names(envelopes::REGISTRY)),
        ("parts/synth/amp", part_names(amp::REGISTRY)),
        ("parts/effects", part_names(effects::REGISTRY)),
        (
            "parts/synth/modulators",
            modulators::REGISTRY.iter().map(|part| part.name).collect(),
        ),
    ]
}

/// Every registered part of every kind, the shared ones once for each kind that offers them.
#[cfg(test)]
fn every_part() -> Vec<&'static Part> {
    use crate::parts::effects;
    use crate::parts::synth::{amp, envelopes, filters, modulators, oscillators};
    let mut parts: Vec<&'static Part> = Vec::new();
    parts.extend(oscillators::REGISTRY.iter().filter_map(Registered::part));
    parts.extend(filters::REGISTRY.iter().filter_map(Registered::part));
    parts.extend(envelopes::REGISTRY.iter().filter_map(Registered::part));
    parts.extend(amp::REGISTRY.iter().filter_map(Registered::part));
    parts.extend(effects::REGISTRY.iter().filter_map(Registered::part));
    parts.extend(modulators::REGISTRY.iter().copied());
    parts
}

/// The names a Mode setting shows for its choices, in the order it lists them, or None for a setting that is no Mode.
#[cfg(test)]
fn mode_names(setting: &crate::parts::Setting) -> Option<Vec<&'static str>> {
    use crate::parts::Control;
    let modes = [spec::MODE, spec::GATE_MODE];
    if !modes.contains(&setting.key) {
        return None;
    }
    match setting.control {
        Control::Choice { names, .. } => Some(names.to_vec()),
        Control::Named { choices, shown } => Some(
            choices
                .iter()
                .filter_map(|choice| lookup(shown, choice).copied())
                .collect(),
        ),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every part's Mode lists its choices by the names it shows, ignoring case, as UX_DRAWING.md's PK1 asks.
    #[test]
    fn every_parts_mode_lists_its_choices_by_name() {
        for part in every_part() {
            for setting in part.settings {
                let Some(names) = mode_names(setting) else {
                    continue;
                };
                let mut by_name = names.clone();
                by_name.sort_by_key(|name| name.to_lowercase());
                assert_eq!(names, by_name, "{} {}", part.name, setting.key);
            }
        }
    }

    /// Every file in a component folder is a registered component's or one of the helpers its kind declares, and every
    /// registered file exists: a component added but never registered, or registered but never written, fails here.
    #[test]
    fn every_component_file_is_registered() {
        let source = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(spec::SRC);
        let shared = "mod.rs";
        for (folder, registered, helpers) in folders() {
            let mut files: Vec<String> = std::fs::read_dir(source.join(folder))
                .unwrap_or_else(|problem| panic!("the {folder} folder: {problem}"))
                .filter_map(|entry| {
                    entry
                        .ok()
                        .map(|entry| entry.file_name().to_string_lossy().to_string())
                })
                .filter(|name| name.ends_with(".rs") && name != shared)
                .collect();
            files.sort();
            for file in &files {
                let known = registered.contains(&file.as_str()) || helpers.contains(&file.as_str());
                assert!(
                    known,
                    "{folder}/{file} is in no registry and is no declared helper"
                );
            }
            for file in &registered {
                assert!(
                    *file == shared || files.iter().any(|found| found == file),
                    "{folder}/{file} is registered but missing"
                );
            }
        }
    }

    /// Every folder of a kind's subtree is a registered part's, and every registered part's folder exists, for every
    /// kind of part: a part added but never registered, or registered but never written, fails here.
    #[test]
    fn every_part_folder_is_registered() {
        let source = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(spec::SRC);
        for (folder, mut registered) in part_folders() {
            let mut folders: Vec<String> = std::fs::read_dir(source.join(folder))
                .unwrap_or_else(|problem| panic!("the {folder} folder: {problem}"))
                .filter_map(Result::ok)
                .filter(|entry| entry.path().is_dir())
                .map(|entry| entry.file_name().to_string_lossy().to_string())
                .collect();
            folders.sort();
            registered.sort_unstable();
            assert_eq!(folders, registered, "{folder}");
        }
    }
}
