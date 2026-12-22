// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What the commit check's readers of the Rust source share: the walk of the source's files, and the lines a change
//! adds.

use std::collections::{BTreeMap, BTreeSet};
use std::process::{Command, ExitCode};

use crate::rename_only::is_rename_only;

pub(crate) mod accepted_findings;
pub mod bool_parameters;
pub mod chains;
pub mod code_forms;
pub(crate) mod code_text;
pub mod crate_lines;
pub mod dead_code;
pub mod duplicate_functions;
pub mod error_types;
pub mod import_groups;
pub mod lint_limits;
pub(crate) mod macro_arguments;
pub mod main_paths;
pub mod named_values;
pub mod object_privacy;
pub(crate) mod parent_imports;
pub mod preludes;
pub(crate) mod program_walk;
pub mod rename_only;
pub mod repeated_chains;
pub mod repeated_closures;
pub(crate) mod repeated_code;
pub mod repeated_matches;
pub mod retired_names;
pub(crate) mod rust_names;
pub(crate) mod scip;
pub mod setting_keys;
pub mod sound_outputs;
pub(crate) mod test_modules;
pub mod touched_functions;
pub mod type_names;
pub mod unused_items;

/// The folders of Rust the checks read, and a change's lines are read in: the program's crates and the development
/// tools' crates.
pub(crate) const RUST_FOLDERS: [&str; 2] = [rust_names::SRC, rust_names::DEVELOPMENT];
/// A Rust file's suffix.
pub(crate) const RUST_SUFFIX: &str = ".rs";
/// The build's own folder, which no check reads.
pub(crate) const BUILT: &str = "/target/";
/// The checks' samples, which hold what each check must find and so are passed over when the program is checked.
pub(crate) const SAMPLES: &str = "development/checks/tests/data/";
/// What a check says of a file it cannot read.
pub(crate) const UNREADABLE: &str = "cannot be read";
/// What a check says of a file it cannot parse.
pub(crate) const UNPARSED: &str = "cannot be parsed";
/// The exit code of a check that reported something, which the commit check reads.
pub const REPORTED: u8 = 1;
/// The exit code of a check that failed to run.
pub(crate) const FAILED: u8 = 2;
/// The git commands a change is read by: its diff from the last commit with no lines of context, and the files git does
/// not track yet, leaving out what it ignores; and how a diff marks a file, its hunks and its added lines.
const DIFF_ARGUMENTS: [&str; 6] = [
    rust_names::DIFF,
    "HEAD",
    "-U0",
    "--",
    rust_names::SRC,
    rust_names::DEVELOPMENT,
];
const UNTRACKED_ARGUMENTS: [&str; 6] = [
    "ls-files",
    "--others",
    "--exclude-standard",
    "--",
    rust_names::SRC,
    rust_names::DEVELOPMENT,
];
const ADDED_FILE: &str = "+++ b/";
const OTHER_FILE: &str = "+++ ";
const HUNK: &str = "@@";
const HUNK_START: char = '+';
const ADDED_LINE: &str = "+";
const REMOVED_LINE: &str = "-";
/// How a diff starts each file it holds.
const FILE_HEADER: &str = "diff ";
/// The comma between a hunk's first line and its count of lines, such as +12,3.
const HUNK_COUNT_SEPARATOR: char = ',';

/// One hunk of a change's diff: the file it changes, the line its added lines start on, and the lines it removes
/// and adds.
struct Hunk {
    path: String,
    start: usize,
    removed: Vec<String>,
    added: Vec<String>,
}

/// Open a hunk from its header in the file being read, and say whether one was opened: a file the change removes has
/// no lines to read.
fn open_hunk(hunks: &mut Vec<Hunk>, path: Option<&String>, header: &str) -> bool {
    let Some(path) = path else {
        return false;
    };
    hunks.push(Hunk {
        path: path.clone(),
        start: hunk_start(header),
        removed: Vec::new(),
        added: Vec::new(),
    });
    true
}

/// Put a line of a diff's hunk among the lines the hunk adds or removes.
fn push_hunk_line(hunks: &mut [Hunk], line: &str) {
    let Some(hunk) = hunks.last_mut() else {
        return;
    };
    if let Some(added) = line.strip_prefix(ADDED_LINE) {
        hunk.added.push(added.to_string());
    } else if let Some(removed) = line.strip_prefix(REMOVED_LINE) {
        hunk.removed.push(removed.to_string());
    }
}

/// The hunks of the diff between the last commit and the working tree, in the source.
fn diff_hunks() -> Vec<Hunk> {
    let mut hunks = Vec::new();
    let mut path = None::<String>;
    let mut in_hunk = false;
    for line in git(&DIFF_ARGUMENTS).lines() {
        if line.starts_with(FILE_HEADER) {
            in_hunk = false;
        } else if line.starts_with(HUNK) {
            in_hunk = open_hunk(&mut hunks, path.as_ref(), line);
        } else if in_hunk {
            push_hunk_line(&mut hunks, line);
        } else if let Some(file) = line.strip_prefix(ADDED_FILE) {
            path = Some(file.to_string());
        } else if line.starts_with(OTHER_FILE) {
            path = None;
        }
    }
    hunks
}

/// The lines some hunks add, by file, with every file git does not track yet read whole, as None.
fn lines_added_by(hunks: &[&Hunk]) -> BTreeMap<String, Option<BTreeSet<usize>>> {
    let mut lines: BTreeMap<String, Option<BTreeSet<usize>>> = BTreeMap::new();
    for hunk in hunks.iter().filter(|hunk| !hunk.added.is_empty()) {
        let added = lines
            .entry(hunk.path.clone())
            .or_insert_with(|| Some(BTreeSet::new()));
        let numbers = hunk.start..hunk.start + hunk.added.len();
        added.get_or_insert_with(BTreeSet::new).extend(numbers);
    }
    for file in git(&UNTRACKED_ARGUMENTS).lines() {
        lines.insert(file.to_string(), None);
    }
    lines
}

/// The lines of the source the working tree adds to the last commit, by file; a file git does not track yet is read
/// whole, as None.
pub(crate) fn added_lines() -> BTreeMap<String, Option<BTreeSet<usize>>> {
    let hunks = diff_hunks();
    let every: Vec<&Hunk> = hunks.iter().collect();
    lines_added_by(&every)
}

/// The added lines that change what a function is, by file: those of every hunk but the ones that only rename or
/// move a line break, which leave a function as it was (.claude/core/CODE.md, "The code").
pub(crate) fn touched_lines() -> BTreeMap<String, Option<BTreeSet<usize>>> {
    let hunks = diff_hunks();
    let changing = hunks
        .iter()
        .filter(|hunk| !is_rename_only(&hunk.removed, &hunk.added));
    let changing: Vec<&Hunk> = changing.collect();
    lines_added_by(&changing)
}

/// The first line a hunk adds, from its header, such as the 12 of `@@ -10,2 +12,3 @@`.
fn hunk_start(header: &str) -> usize {
    let start = header
        .split(' ')
        .find_map(|part| part.strip_prefix(HUNK_START));
    let first = start.and_then(|start| start.split(HUNK_COUNT_SEPARATOR).next());
    first.and_then(|first| first.parse().ok()).unwrap_or(0)
}

/// What a git command prints.
fn git(arguments: &[&str]) -> String {
    Command::new(rust_names::GIT)
        .args(arguments)
        .output()
        .map(|output| String::from_utf8_lossy(&output.stdout).to_string())
        .unwrap_or_default()
}

/// The folders and the file endings that hold only tests: a crate's `tests/` folder, the tests' own crate, the
/// helpers of a crate's tests, a file of tests beside the code it tests, and a file of helpers its tests share.
const TEST_FOLDERS: [&str; 2] = ["/tests/", "/testing/"];
const TEST_FILE_ENDINGS: [&str; 2] = ["tests.rs", "/testing.rs"];

/// Whether a file holds only tests or what only tests use.
pub(crate) fn is_test_file(path: &str) -> bool {
    let in_folder = TEST_FOLDERS.iter().any(|folder| path.contains(folder));
    in_folder
        || TEST_FILE_ENDINGS
            .iter()
            .any(|ending| path.ends_with(ending))
}

/// Whether an item is compiled only for the tests, a `#[cfg(test)]` module above all.
pub(crate) fn is_test_only(attributes: &[syn::Attribute]) -> bool {
    attributes.iter().any(|attribute| {
        attribute.path().is_ident(rust_names::CFG)
            && attribute
                .parse_args::<syn::Ident>()
                .is_ok_and(|argument| argument == rust_names::TEST)
    })
}

/// Whether an item is a test, or built only where the tests are, by a `cfg` naming them alone or among others, as
/// `#[cfg(any(test, feature = "testing"))]`.
pub(crate) fn is_test_item(attributes: &[syn::Attribute]) -> bool {
    attributes.iter().any(|attribute| {
        attribute.path().is_ident(rust_names::TEST) || is_built_for(attribute, rust_names::TEST)
    })
}

/// Whether an item is a test, or built only for the tests or for the feature a crate lends its tests' helpers by, as
/// `#[cfg(feature = "testing")]`.
pub(crate) fn is_testing_item(attributes: &[syn::Attribute]) -> bool {
    let is_for_testing = |attribute: &syn::Attribute| is_built_for(attribute, rust_names::TESTING);
    is_test_item(attributes) || attributes.iter().any(is_for_testing)
}

/// Whether an attribute is a `cfg` that names a condition, and not to leave out what is built for it.
fn is_built_for(attribute: &syn::Attribute, condition: &str) -> bool {
    let names = attribute.meta.require_list();
    let names = names.map(|list| list.tokens.to_string());
    let is_named = names.is_ok_and(|names| {
        let words: Vec<&str> = names.split(|mark: char| !mark.is_alphanumeric()).collect();
        words.contains(&condition) && !words.contains(&rust_names::NOT)
    });
    attribute.path().is_ident(rust_names::CFG) && is_named
}

/// The name of a type written as a path, its modules and its own types left out.
pub(crate) fn type_name(written: &syn::Type) -> Option<String> {
    let syn::Type::Path(path) = written else {
        return None;
    };
    last_name(&path.path)
}

/// The last name of a path, a type's or a trait's own.
pub(crate) fn last_name(path: &syn::Path) -> Option<String> {
    let last = path.segments.last();
    last.map(|segment| segment.ident.to_string())
}

/// An item's attributes, where it is a kind that has them and can be compiled only for the tests.
pub(crate) fn item_attributes(item: &syn::Item) -> &[syn::Attribute] {
    match item {
        syn::Item::Fn(function) => &function.attrs,
        syn::Item::Impl(block) => &block.attrs,
        syn::Item::Mod(module) => &module.attrs,
        syn::Item::Const(constant) => &constant.attrs,
        syn::Item::Static(value) => &value.attrs,
        syn::Item::Trait(declared) => &declared.attrs,
        syn::Item::Enum(declared) => &declared.attrs,
        _ => &[],
    }
}

/// How a line of a table of items starts a comment, and what stands between a line's file, its item's name and what
/// follows.
const TABLE_COMMENT: &str = "#";
const TABLE_SEPARATOR: char = ' ';

/// The items a table of items lists, each line a file and an item's name, anything after them a reason: the lines
/// that start `#` and blank lines left out.
pub(crate) fn listed_items(table: &str) -> Vec<(String, String)> {
    table
        .lines()
        .filter(|line| !line.starts_with(TABLE_COMMENT) && !line.trim().is_empty())
        .filter_map(|line| {
            let mut words = line.split(TABLE_SEPARATOR);
            Some((words.next()?.to_string(), words.next()?.to_string()))
        })
        .collect()
}

/// A Rust file's syntax tree, or why the file cannot be read or parsed.
pub(crate) fn read_tree(path: &str) -> Result<syn::File, String> {
    let text = std::fs::read_to_string(path).map_err(|_| format!("{path}: {UNREADABLE}"))?;
    syn::parse_file(&text).map_err(|problem| format!("{path}: {UNPARSED}: {problem}"))
}

/// Whether every file a check was given could be read and parsed.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum SourceReading {
    Whole,
    SomeUnreadable,
}

/// The syntax trees of the files, each with its path, and whether every file could be read, each problem printed.
pub(crate) fn read_trees(paths: &[String]) -> (Vec<(&str, syn::File)>, SourceReading) {
    let mut trees = Vec::new();
    let mut reading = SourceReading::Whole;
    for path in paths {
        match read_tree(path) {
            Ok(tree) => trees.push((path.as_str(), tree)),
            Err(problem) => {
                eprintln!("{problem}");
                reading = SourceReading::SomeUnreadable;
            }
        }
    }
    (trees, reading)
}

/// How a check ends: failed where a file could not be read, reported where its report says anything, else clean.
pub(crate) fn exit_code(report: &[String], reading: SourceReading) -> ExitCode {
    if reading == SourceReading::SomeUnreadable {
        ExitCode::from(FAILED)
    } else if !report.is_empty() {
        ExitCode::from(REPORTED)
    } else {
        ExitCode::SUCCESS
    }
}

/// The files a reader of the program's own code reads: those named, or else every Rust file of `src/` that holds no
/// tests and is not built.
pub(crate) fn program_files(named: &[String]) -> Vec<String> {
    if !named.is_empty() {
        return named.to_vec();
    }
    let mut every = Vec::new();
    every_file(std::path::Path::new(rust_names::SRC), &mut every);
    every
        .retain(|path| path.ends_with(RUST_SUFFIX) && !path.contains(BUILT) && !is_test_file(path));
    every
}

/// Every file of the folders of Rust the checks read.
pub(crate) fn every_rust_file() -> Vec<String> {
    let mut files = Vec::new();
    for folder in RUST_FOLDERS {
        every_file(std::path::Path::new(folder), &mut files);
    }
    files
}

/// Every file under a folder and its folders, the build's output and installed packages left out.
pub(crate) fn every_file(folder: &std::path::Path, files: &mut Vec<String>) {
    let Ok(entries) = std::fs::read_dir(folder) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let is_not_written_here = path.file_name().is_some_and(|name| {
            rust_names::NOT_WRITTEN_HERE
                .iter()
                .any(|skipped| name == *skipped)
        });
        if path.is_dir() && !is_not_written_here {
            every_file(&path, files);
        } else if let Some(text) = path.to_str() {
            files.push(text.to_string());
        }
    }
}
