// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! No page of the tracker names a part's type (CLAUDE.md, S21): a type a part's registry holds is named in the tracker
//! only in its tables of ready-made sounds, so that no page decides by a part's name. Parts may name each other. A type
//! is named by the constant its description names it with, or by any constant of the synthesis crate's word files
//! holding its name that is no setting's key, as Drive is both a setting and an effect. Tests are left out: a test
//! names the types it plays.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use llamatron_synthesis::synth::{amp, envelopes, filters, modulators, oscillators, SHARED};
use llamatron_synthesis::{effects, Layout, LayoutItem, Part};

/// The workspace's folder, the parts' files of words, the parts' folder, and the tracker's.
const WORD_FILES: [&str; 2] =
    ["synthesis/src/constants/spec.rs", "synthesis/src/constants/file_format.rs"];
const PARTS_FOLDER: &str = "synthesis/src";
const TRACKER_FOLDER: &str = "tracker/src";
/// The tracker's tables of ready-made sounds, which name the types each combines.
const READY_MADE: &str = "tracker/src/tables";
/// Where a file's tests begin, after which nothing is read; the end of the name of a file of tests alone, such as a
/// page's tests or one tab's; a type's folder's file of its own names; and a Rust file's suffix.
const TESTS_BEGIN: &str = "#[cfg(test)]";
const TESTS_FILE: &str = "tests.rs";
const OWN_NAMES_FILE: &str = "names.rs";
const RUST_SUFFIX: &str = ".rs";
/// How a path's parts are joined.
const PATH_JOIN: &str = "::";
/// The mark after a constant's name, before its type; the end of a field in a description; and how an identifier
/// joins its words.
const TYPE_MARK: char = ':';
const FIELD_END: char = ',';

/// How a description names its type, and how a constant is written in a word file.
const PART_NAME: &str = "name: ";
const CONSTANT: &str = "pub const ";
const IMPL: &str = "impl ";

/// The workspace's source folder.
fn source() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).parent().map(Path::to_path_buf).unwrap_or_default()
}

/// Every type a part's registry describes by a Part, the shared parts among them.
fn every_type() -> Vec<&'static Part> {
    let mut parts: Vec<&'static Part> =
        oscillators::REGISTRY.iter().map(|entry| entry.part).collect();
    parts.extend(filters::REGISTRY.iter().filter_map(|entry| entry.part));
    parts.extend(amp::REGISTRY.iter().map(|entry| entry.part));
    parts.extend(envelopes::REGISTRY.iter().filter_map(|entry| entry.part));
    parts.extend(modulators::REGISTRY.iter().map(|entry| entry.part));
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
            && path.file_name().is_some_and(|name| !name.to_string_lossy().ends_with(TESTS_FILE))
        {
            files.push(path);
        }
    }
}

/// The text a line's constant holds, where the line writes one: its name and its text.
fn constant_of(line: &str) -> Option<(String, String)> {
    let rest = line.trim().strip_prefix(CONSTANT)?;
    let (name, after) = rest.split_once(TYPE_MARK)?;
    let text = after.split('"').nth(1)?;
    Some((name.trim().to_string(), text.to_string()))
}

/// Every constant of the parts' word files by the path a file names it through, such as `spec::LADDER` or
/// `file_format::Duty::HALF`, and the text it holds.
fn part_words() -> BTreeMap<String, String> {
    let mut paths = BTreeMap::new();
    for file in WORD_FILES {
        // A word file is its module, named as the file is.
        let path_of_file = source().join(file);
        assert!(path_of_file.is_file(), "a word file the test reads is missing: {file}");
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
            let path = match (&holder, line.starts_with(' ')) {
                (Some(holder), true) => [module, holder, &name].join(PATH_JOIN),
                _ => [module, &name].join(PATH_JOIN),
            };
            paths.insert(path, text);
        }
    }
    paths
}

/// The paths of the parts' words a text names, each where it stands.
fn named_paths<'a>(text: &str, paths: &'a BTreeMap<String, String>) -> Vec<&'a String> {
    paths
        .keys()
        .filter(|path| {
            text.match_indices(path.as_str()).any(|(at, _)| {
                let after = text[at + path.len()..].chars().next();
                let before = text[..at].chars().next_back();
                let in_a_name = |next: char| next.is_alphanumeric() || next == '_';
                let ends = after.is_none_or(|next| !in_a_name(next));
                let starts = before.is_none_or(|last| !in_a_name(last));
                ends && starts
            })
        })
        .collect()
}

/// Every type's name: each described type's, then each effect's.
fn type_names(types: &[&Part]) -> Vec<&'static str> {
    let mut names: Vec<&'static str> = types.iter().map(|part| part.name).collect();
    names.extend(effects::REGISTRY.iter().map(|entry| entry.name));
    names
}

/// The folder each type's description stands in, by its name, and the constant it names its type with, by the path
/// others name it through: the folder of the file whose part names it.
fn owners(
    names: &[&str],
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
            let Some(text) = text.filter(|text| names.contains(&text.as_str())) else {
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
    keys.extend(effects::REGISTRY.iter().flat_map(|entry| (entry.names)()));
    keys
}

/// What a type lays out for each item of its list, if it has one.
fn list_items(part: &Part) -> Vec<&'static LayoutItem> {
    match part.layout {
        Layout::OneOfList(list) => list.columns.iter().flat_map(|column| column.items).collect(),
        Layout::InOrder | Layout::Items(_) | Layout::Columns(_) | Layout::Object => Vec::new(),
    }
}

#[test]
fn no_tracker_page_names_a_part() {
    let types = every_type();
    let mut paths = part_words();
    let (owners, naming) = owners(&type_names(&types), &paths);
    let keys = setting_keys(&types);
    // A constant of the word files names a type where it holds its name and is no setting's key.
    paths.retain(|path, text| naming.contains_key(path) || !keys.contains(&text.as_str()));
    paths.extend(naming);
    let mut files = Vec::new();
    rust_files(&source().join(TRACKER_FOLDER), &mut files);
    let ready_made = source().join(READY_MADE);
    let mut found = Vec::new();
    for file in files.iter().filter(|file| !file.starts_with(&ready_made)) {
        let text = read_before_tests(file);
        for path in named_paths(&text, &paths) {
            if owners.contains_key(&paths[path]) {
                let shown = file.strip_prefix(source()).unwrap_or(file).display().to_string();
                found.push(format!("{shown} names {path}"));
            }
        }
    }
    assert!(found.is_empty(), "{}", found.join("\n"));
}
