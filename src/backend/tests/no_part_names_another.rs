// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! No part names another: every type a part's registry holds is named only in its own folder and in its kind's own
//! files, which register it, and nowhere in the tracker but its tables of ready-made sounds; so that changing a type
//! changes its folder alone, and no part or page decides by another part's name. A type is named by the constant its
//! description names it with, or by any constant of the names crate holding its name that is no setting's key, as
//! Drive is both a setting and an effect. Tests are left out: a test names the types it plays.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use llamatron_backend::parts::synth::{amp, envelopes, filters, modulators, oscillators, SHARED};
use llamatron_backend::parts::{effects, Layout, LayoutItem, Part};
use llamatron_names::characters;

/// The workspace's folder, the names crate's files of constants, the parts' folder, and the tracker's.
const NAMES_FILES: [&str; 3] = [
    "names/src/spec.rs",
    "names/src/words.rs",
    "names/src/file_format/sound.rs",
];
const PARTS_FOLDER: &str = "backend/src/parts";
const TRACKER_FOLDER: &str = "tracker/src";
/// The tracker's tables of ready-made sounds, which name the types each combines.
const READY_MADE: &str = "tracker/src/tables";
/// Where a file's tests begin, after which nothing is read; a file of tests alone; a kind's own file; a type's
/// folder's file of its own names; and a Rust file's suffix.
const TESTS_BEGIN: &str = "#[cfg(test)]";
const TESTS_FILE: &str = "tests.rs";
const KIND_FILE: &str = "mod.rs";
const OWN_NAMES_FILE: &str = "names.rs";
const RUST_SUFFIX: &str = ".rs";
/// How a path's parts are joined.
const PATH_JOIN: &str = "::";
/// The mark after a constant's name, before its type; the end of a field in a description; and how an identifier
/// joins its words.
const TYPE_MARK: char = ':';
const FIELD_END: char = ',';

/// How a description names its type, and how a constant is written in the names crate.
const PART_NAME: &str = "name: ";
const CONSTANT: &str = "pub const ";
const IMPL: &str = "impl ";

/// The workspace's source folder.
fn source() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .map(Path::to_path_buf)
        .unwrap_or_default()
}

/// Every type a part's registry holds, the shared parts among them.
fn every_type() -> Vec<&'static Part> {
    let mut parts: Vec<&'static Part> = oscillators::REGISTRY
        .iter()
        .map(|entry| entry.part)
        .collect();
    parts.extend(filters::REGISTRY.iter().filter_map(|entry| entry.part));
    parts.extend(amp::REGISTRY.iter().map(|entry| entry.part));
    parts.extend(envelopes::REGISTRY.iter().filter_map(|entry| entry.part));
    parts.extend(modulators::REGISTRY.iter().copied());
    parts.extend(effects::REGISTRY.iter().map(|entry| entry.part));
    parts.extend(SHARED.iter().copied());
    parts
}

/// A file's text up to where its tests begin.
fn read_before_tests(path: &Path) -> String {
    let text = std::fs::read_to_string(path).unwrap_or_default();
    match text.find(TESTS_BEGIN) {
        Some(at) => text[..at].to_string(),
        None => text,
    }
}

/// Every Rust file under a folder, but files of tests alone.
fn rust_files(folder: &Path, files: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(folder) else {
        return;
    };
    for entry in entries.filter_map(Result::ok) {
        let path = entry.path();
        if path.is_dir() {
            rust_files(&path, files);
        } else if path.to_string_lossy().ends_with(RUST_SUFFIX)
            && path.file_name().is_some_and(|name| name != TESTS_FILE)
        {
            files.push(path);
        }
    }
}

/// The text a line's constant holds, where the line writes one: its name and its text.
fn constant_of(line: &str) -> Option<(String, String)> {
    let rest = line.trim().strip_prefix(CONSTANT)?;
    let (name, after) = rest.split_once(TYPE_MARK)?;
    let text = after.split(characters::QUOTE).nth(1)?;
    Some((name.trim().to_string(), text.to_string()))
}

/// Every constant of the names crate by the path a file names it through, such as `spec::LADDER` or
/// `file_format::Duty::HALF`, and the text it holds.
fn names_crate() -> BTreeMap<String, String> {
    let mut paths = BTreeMap::new();
    for file in NAMES_FILES {
        // A file of the names crate is its module, named as the file is.
        let path_of_file = source().join(file);
        let module = path_of_file
            .file_stem()
            .map(|stem| stem.to_string_lossy().to_string())
            .unwrap_or_default();
        let module = module.as_str();
        let mut holder: Option<String> = None;
        for line in read_before_tests(&path_of_file).lines() {
            if let Some(rest) = line.strip_prefix(IMPL) {
                holder = rest.split_whitespace().next().map(str::to_string);
            }
            let Some((name, text)) = constant_of(line) else {
                continue;
            };
            // A constant indented under an impl is the impl's own, named through it.
            let path = match (&holder, line.starts_with(characters::SPACE)) {
                (Some(holder), true) => [module, holder, &name].join(PATH_JOIN),
                _ => [module, &name].join(PATH_JOIN),
            };
            paths.insert(path, text);
        }
    }
    paths
}

/// The paths of the names crate a text names, each where it stands.
fn named_paths<'a>(text: &str, paths: &'a BTreeMap<String, String>) -> Vec<&'a String> {
    paths
        .keys()
        .filter(|path| {
            text.match_indices(path.as_str()).any(|(at, _)| {
                let after = text[at + path.len()..].chars().next();
                let before = text[..at].chars().next_back();
                let in_a_name =
                    |next: char| next.is_alphanumeric() || next == characters::WORD_JOINER;
                let ends = after.is_none_or(|next| !in_a_name(next));
                let starts = before.is_none_or(|last| !in_a_name(last));
                ends && starts
            })
        })
        .collect()
}

/// The folder each type's description stands in, by its name, and the constant it names its type with, by the path
/// others name it through: the folder of the file whose part names it.
fn owners(
    types: &[&Part],
    paths: &BTreeMap<String, String>,
) -> (BTreeMap<String, PathBuf>, BTreeMap<String, String>) {
    let mut files = Vec::new();
    rust_files(&source().join(PARTS_FOLDER), &mut files);
    let mut owners = BTreeMap::new();
    let mut naming = BTreeMap::new();
    for file in files {
        let folder = file.parent().map(Path::to_path_buf).unwrap_or_default();
        let own_names = read_before_tests(&folder.join(OWN_NAMES_FILE));
        for line in read_before_tests(&file).lines() {
            let Some(named) = line.trim().strip_prefix(PART_NAME) else {
                continue;
            };
            let named = named.trim_end_matches(FIELD_END);
            let text = paths.get(named).cloned().or_else(|| {
                let own = named.rsplit(PATH_JOIN).next()?;
                own_names
                    .lines()
                    .filter_map(constant_of)
                    .find(|(name, _)| name == own)
                    .map(|(_, text)| text)
            });
            let Some(text) = text.filter(|text| types.iter().any(|part| part.name == text)) else {
                continue;
            };
            // A constant of the folder's own names is named elsewhere through its folder.
            let through = if paths.contains_key(named) {
                named.to_string()
            } else {
                let folder_name = folder.file_name().unwrap_or_default().to_string_lossy();
                [folder_name.as_ref(), named].join(PATH_JOIN)
            };
            naming.insert(through, text.clone());
            owners.insert(text, folder.clone());
        }
    }
    (owners, naming)
}

/// Every setting's key of every type, a list's items' among them, which a type's name may share in its text.
fn setting_keys(types: &[&Part]) -> Vec<&'static str> {
    let mut keys = Vec::new();
    for part in types {
        keys.extend(part.settings.iter().map(|setting| setting.key));
        for item in list_items(part) {
            if let LayoutItem::Setting(setting) | LayoutItem::When(_, setting) = item {
                keys.push(setting.key);
            }
        }
    }
    keys
}

/// What a type lays out for each item of its list, if it has one.
fn list_items(part: &Part) -> Vec<&'static LayoutItem> {
    match part.layout {
        Layout::List(list) => list.items.iter().collect(),
        Layout::OneOfList(list) => list
            .columns
            .iter()
            .flat_map(|column| column.items)
            .collect(),
        Layout::InOrder | Layout::Items(_) | Layout::Columns(_) => Vec::new(),
    }
}

/// Whether a type is one several kinds share, which each kind registers from its own folder beside the kinds'.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Shared {
    Yes,
    No,
}

/// Whether a file of the parts may name a type: one in the type's own folder, or its kind's own file, which registers
/// it; a type several kinds share, any kind's own file beside its folder.
fn may_name(file: &Path, owner: &Path, shared: Shared) -> bool {
    let in_own_folder = file.starts_with(owner);
    let is_kind_file = file.file_name().is_some_and(|name| name == KIND_FILE);
    let kind_file = is_kind_file
        && owner
            .parent()
            .is_some_and(|kind| file.parent() == Some(kind));
    let shared_in_kind = shared == Shared::Yes
        && is_kind_file
        && owner.parent() == file.parent().and_then(Path::parent);
    in_own_folder || kind_file || shared_in_kind
}

#[test]
fn no_part_or_page_names_another_part() {
    let types = every_type();
    let mut paths = names_crate();
    let (owners, naming) = owners(&types, &paths);
    let keys = setting_keys(&types);
    // A constant of the names crate names a type where it holds its name and is no setting's key.
    paths.retain(|path, text| naming.contains_key(path) || !keys.contains(&text.as_str()));
    paths.extend(naming);
    let mut files = Vec::new();
    rust_files(&source().join(PARTS_FOLDER), &mut files);
    rust_files(&source().join(TRACKER_FOLDER), &mut files);
    let ready_made = source().join(READY_MADE);
    let mut found = Vec::new();
    for file in files.iter().filter(|file| !file.starts_with(&ready_made)) {
        let text = read_before_tests(file);
        for path in named_paths(&text, &paths) {
            let Some(owner) = owners.get(&paths[path]) else {
                continue;
            };
            let text = paths[path].as_str();
            let shared = if SHARED.iter().any(|part| part.name == text) {
                Shared::Yes
            } else {
                Shared::No
            };
            if !may_name(file, owner, shared) {
                let shown = file
                    .strip_prefix(source())
                    .unwrap_or(file)
                    .display()
                    .to_string();
                found.push(format!("{shown} names {path}"));
            }
        }
    }
    assert!(found.is_empty(), "{}", found.join("\n"));
}
