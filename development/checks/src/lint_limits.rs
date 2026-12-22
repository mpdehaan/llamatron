// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The check that the shape lints' limits only go down (.claude/core/CODE.md, "The code"): each crate's `clippy.toml`
//! holds its limits on a function's lines, its nesting, its arguments and its cognitive complexity (how many branches
//! and how deeply nested), set at the crate's worst function and lowered
//! as functions are brought up, and no change may raise one or take one out.
//!
//! Run with no arguments, it compares the limits of every crate the last commit held, wherever its folder stands, with
//! the last commit's, a crate taken out since then left alone; with two files named, the second with the first, as the
//! check's own tests do. It prints each limit raised or taken out, and fails where it prints any.

use std::path::Path;
use std::process::ExitCode;

use toml_edit::DocumentMut;

use crate::changed_lines::{git, LAST_COMMIT};
use crate::{rust_names, FAILED, REPORTED};

/// The file in each crate that holds its limits, and the limits held.
const LIMITS_FILE: &str = "clippy.toml";
const LIMITS: [&str; 4] = [
    "too-many-lines-threshold",
    "excessive-nesting-threshold",
    "too-many-arguments-threshold",
    "cognitive-complexity-threshold",
];
/// How the last commit's files are listed, each from the top folder.
const COMMITTED_FILES: [&str; 8] = [
    "ls-tree",
    "-r",
    "--name-only",
    "--full-tree",
    LAST_COMMIT,
    "--",
    rust_names::SRC,
    rust_names::DEVELOPMENT,
];
/// What a report says after the limit's name and its value before, and what an error says of a file that is no TOML.
const RAISED: &str = "is raised: the shape lints' limits only go down";
const TAKEN_OUT: &str = "is taken out: each crate's file states every limit of the shape lints";
const UNREADABLE: &str = "cannot be read as TOML";

/// Each limit a text of TOML holds, by name, where it holds it as a whole number.
fn limits_of(text: &str) -> Result<Vec<(&'static str, i64)>, String> {
    let document: DocumentMut = text
        .parse()
        .map_err(|problem| format!("{UNREADABLE}: {problem}"))?;
    let held = LIMITS
        .iter()
        .filter_map(|name| document.get(name)?.as_integer().map(|value| (*name, value)))
        .collect();
    Ok(held)
}

/// A crate's limits file before a change and after it.
struct LimitsChange {
    path: String,
    older: String,
    newer: String,
}

impl LimitsChange {
    /// What the change does to each limit it raises or takes out.
    fn faults(&self) -> Result<Vec<String>, String> {
        let after = limits_of(&self.newer)?;
        let mut faults = Vec::new();
        for (name, was) in limits_of(&self.older)? {
            let now = after.iter().find(|(limit, _)| *limit == name);
            match now {
                None => faults.push(format!("{}: {name} {was} {TAKEN_OUT}", self.path)),
                Some((_, now)) if *now > was => {
                    faults.push(format!("{}: {name} {was} -> {now} {RAISED}", self.path));
                }
                Some(_) => {}
            }
        }
        Ok(faults)
    }
}

/// The limits file of every crate the last commit held, as a path from the top folder.
fn committed_limits_files() -> Result<Vec<String>, String> {
    let listed = git(&COMMITTED_FILES)?;
    let named = |path: &&str| Path::new(path).file_name() == Some(LIMITS_FILE.as_ref());
    Ok(listed.lines().filter(named).map(str::to_string).collect())
}

fn read(path: &str) -> Result<String, String> {
    std::fs::read_to_string(path).map_err(|problem| format!("{path}: {problem}"))
}

/// A limits file as it now stands: empty where it is gone and its crate is not, and none where the crate is gone.
fn standing_limits(path: &str) -> Result<Option<String>, String> {
    let file = Path::new(path);
    if file.is_file() {
        return read(path).map(Some);
    }
    let has_crate = file.with_file_name(rust_names::MANIFEST).is_file();
    Ok(has_crate.then(String::new))
}

/// The changes checked: of one file named to another, or of each crate's file since the last commit.
fn changes(named: &[String]) -> Result<Vec<LimitsChange>, String> {
    if let [older, newer] = named {
        return Ok(vec![LimitsChange {
            path: newer.clone(),
            older: read(older)?,
            newer: read(newer)?,
        }]);
    }
    let mut every = Vec::new();
    for path in committed_limits_files()? {
        let Some(newer) = standing_limits(&path)? else {
            continue;
        };
        let older = git(&[rust_names::SHOW, &format!("{LAST_COMMIT}:{path}")])?;
        every.push(LimitsChange { path, older, newer });
    }
    Ok(every)
}

/// Report every limit raised or taken out, and fail where one was or a file cannot be read.
pub fn run(arguments: &[String], report: &mut Vec<String>) -> ExitCode {
    let faults = changes(arguments).and_then(|changes| {
        let faults: Result<Vec<Vec<String>>, String> =
            changes.iter().map(LimitsChange::faults).collect();
        faults.map(|faults| faults.concat())
    });
    match faults {
        Ok(faults) if faults.is_empty() => ExitCode::SUCCESS,
        Ok(faults) => {
            report.extend(faults);
            ExitCode::from(REPORTED)
        }
        Err(problem) => {
            eprintln!("{problem}");
            ExitCode::from(FAILED)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The limits file of the window's program, whose crate stands inside another's folder.
    const NESTED: &str = "src/ux/tauri/clippy.toml";

    #[test]
    fn the_limits_of_a_crate_inside_anothers_folder_are_checked() {
        let files = committed_limits_files().unwrap();
        assert!(files.iter().any(|file| file == NESTED), "{files:?}");
    }
}
