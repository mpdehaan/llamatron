// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The check that the shape lints' limits only go down (.claude/rules/RUST.md, "Lints"): each crate's `clippy.toml`
//! holds its limits on a function's lines, its nesting and its arguments, set at the crate's worst function and lowered
//! as functions are brought up, and no change may raise one.
//!
//! Run with no arguments, it holds every crate's limits against the last commit's, a crate new since then against
//! nothing; with two files named, the second against the first, as the check's own tests do. It prints each limit
//! raised, and fails where it prints any.
// Every item another module uses says what its name and signature cannot (.claude/rules/RUST.md).
#![warn(missing_docs)]

use std::process::{Command, ExitCode};

use llamatron_names::words;
use toml_edit::DocumentMut;

/// Where the crates are, the file in each that holds its limits, and the limits held.
const WORKSPACE: &str = words::SRC;
const LIMITS_FILE: &str = "clippy.toml";
const LIMITS: [&str; 3] = [
    "too-many-lines-threshold",
    "excessive-nesting-threshold",
    "too-many-arguments-threshold",
];
/// How the last commit's copy of a file is read.
const GIT: &str = words::GIT;
const SHOW: &str = words::SHOW;
const LAST_COMMIT: &str = "HEAD:";
const PATH_SEPARATOR: char = '/';
/// What a report says after the limit's name, its value before and after, and the exit code of a file that cannot be
/// read.
const RAISED: &str = "is raised: the shape lints' limits only go down";
const UNREADABLE: &str = "cannot be read as TOML";
const REPORTED: u8 = 1;
const FAILED: u8 = 2;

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

/// Each limit the newer text raises above the older's, with both values; a limit the older lacks is new, not raised.
fn raised(older: &str, newer: &str) -> Result<Vec<(&'static str, i64, i64)>, String> {
    let before = limits_of(older)?;
    let after = limits_of(newer)?;
    let mut found = Vec::new();
    for (name, value) in after {
        let earlier = before.iter().find(|(held, _)| *held == name);
        if let Some((_, was)) = earlier.filter(|(_, was)| value > *was) {
            found.push((name, *was, value));
        }
    }
    Ok(found)
}

/// The last commit's copy of a file, or None where it held none.
fn committed(path: &str) -> Option<String> {
    let shown = Command::new(GIT)
        .arg(SHOW)
        .arg(format!("{LAST_COMMIT}{path}"))
        .output()
        .ok()?;
    shown
        .status
        .success()
        .then(|| String::from_utf8_lossy(&shown.stdout).to_string())
}

/// Every crate's limits file, as a path from the top folder.
fn limits_files() -> Vec<String> {
    let Ok(entries) = std::fs::read_dir(WORKSPACE) else {
        return Vec::new();
    };
    let mut files: Vec<String> = entries
        .flatten()
        .map(|entry| entry.path().join(LIMITS_FILE))
        .filter(|path| path.is_file())
        .filter_map(|path| path.to_str().map(str::to_string))
        .collect();
    files.sort();
    files
}

/// The pairs held against each other: two files named, or each crate's file against the last commit's copy.
fn pairs() -> Result<Vec<(String, String, String)>, String> {
    let named: Vec<String> = std::env::args().skip(1).collect();
    let read =
        |path: &str| std::fs::read_to_string(path).map_err(|problem| format!("{path}: {problem}"));
    if let [older, newer] = named.as_slice() {
        return Ok(vec![(newer.clone(), read(older)?, read(newer)?)]);
    }
    let mut every = Vec::new();
    for path in limits_files() {
        let shown_path = path.replace(std::path::MAIN_SEPARATOR, &PATH_SEPARATOR.to_string());
        if let Some(older) = committed(&shown_path) {
            every.push((shown_path, older, read(&path)?));
        }
    }
    Ok(every)
}

/// Report every limit raised, and fail where one was or a file cannot be read.
fn main() -> ExitCode {
    let pairs = match pairs() {
        Ok(pairs) => pairs,
        Err(problem) => {
            eprintln!("{problem}");
            return ExitCode::from(FAILED);
        }
    };
    let mut reported = false;
    for (path, older, newer) in pairs {
        match raised(&older, &newer) {
            Ok(found) => {
                for (name, was, now) in found {
                    println!("{path}: {name} {was} -> {now} {RAISED}");
                    reported = true;
                }
            }
            Err(problem) => {
                eprintln!("{path}: {problem}");
                return ExitCode::from(FAILED);
            }
        }
    }
    if reported {
        ExitCode::from(REPORTED)
    } else {
        ExitCode::SUCCESS
    }
}
