// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The check of names and comments that point at the retired program (.claude/rules/RUST.md): no name in the Rust holds
//! the word python, and no comment speaks of the retired program or names one of its files. A comment may still say
//! how the Python language writes or rounds a value, since the frozen answers were made by it; and the comparisons
//! with those answers, and the screen tour that replays its keys, speak of the retired program by their nature.
//!
//! Run with no arguments, it reads every Rust file of `src/`; with files named, each of them. It prints each place a
//! file points at the retired program, and fails where it prints any.
// Every item another module uses says what its name and signature cannot (.claude/rules/RUST.md).
#![warn(missing_docs)]

use std::process::ExitCode;

use llamatron_checks::every_file;
use llamatron_names::words;
use syn::visit::Visit;
use syn::Ident;

/// The folder read, a Rust file's suffix, and the samples of the checks' own tests, which break the rules on purpose.
const RUST_FOLDER: &str = words::SRC;
const SAMPLES: &str = "src/checks/tests/data/";
const RUST_SUFFIX: &str = ".rs";
/// What speaks of the retired program by its nature: the comparisons with its frozen answers, the screen tour, and
/// this check, which names what it looks for.
const EXEMPT: [&str; 3] = [
    "src/compare/",
    "src/tracker/src/tour.rs",
    "src/checks/src/retired_names.rs",
];
/// The word no name holds, in lower case.
const RETIRED_WORD: &str = words::RETIRED_LANGUAGE_WORD;
/// The words of a comment that speak of the retired program rather than of the language.
const RETIRED_PHRASES: [&str; 3] = ["the Python", "Python program", words::FROZEN_TREE];
/// A comment's mark, a Python file's suffix, the folder whose tools may be named, and the characters a path is made of
/// besides letters and digits.
const COMMENT_MARK: &str = "//";
const PYTHON_SUFFIX: &str = ".py";
const TOOLS_FOLDER: &str = "internal_tools/";
const PATH_CHARACTERS: [char; 3] = ['/', '_', '.'];
/// What a report says, and what the check exits with where it reports anything or cannot read a file.
const NAMES_IT: &str = "a name holds the word python: name it for what it does";
const SPEAKS_OF_IT: &str = "a comment speaks of the retired program or names one of its files";
const UNREADABLE: &str = "cannot be read";
const UNPARSED: &str = "cannot be parsed";
const REPORTED: u8 = 1;
const FAILED: u8 = 2;

/// The names of a file that hold the retired word, by line.
#[derive(Default)]
struct Names {
    found: Vec<usize>,
}

impl<'tree> Visit<'tree> for Names {
    fn visit_ident(&mut self, name: &'tree Ident) {
        if name.to_string().to_lowercase().contains(RETIRED_WORD) {
            self.found.push(name.span().start().line);
        }
    }
}

/// Whether a comment names a Python file other than a tool of the support folder.
fn names_a_python_file(comment: &str) -> bool {
    comment.match_indices(PYTHON_SUFFIX).any(|(at, _)| {
        let after = comment[at + PYTHON_SUFFIX.len()..].chars().next();
        let ends_a_name = after.is_none_or(|character| !character.is_alphanumeric());
        let start = comment[..at]
            .rfind(|character: char| {
                !(character.is_alphanumeric() || PATH_CHARACTERS.contains(&character))
            })
            .map_or(0, |space| space + 1);
        let path = &comment[start..at];
        ends_a_name && !path.is_empty() && !path.starts_with(TOOLS_FOLDER)
    })
}

/// The comment lines of a file that speak of the retired program, by line.
fn comments_of(text: &str) -> Vec<usize> {
    let mut found = Vec::new();
    for (place, line) in text.lines().enumerate() {
        let Some(at) = line.find(COMMENT_MARK) else {
            continue;
        };
        let comment = &line[at..];
        let speaks = RETIRED_PHRASES
            .iter()
            .any(|phrase| comment.contains(phrase));
        if speaks || names_a_python_file(comment) {
            found.push(place + 1);
        }
    }
    found
}

/// Each place a file points at the retired program, by line, or why the file cannot be read.
fn places_of(path: &str) -> Result<Vec<(usize, &'static str)>, String> {
    let text = std::fs::read_to_string(path).map_err(|_| format!("{path}: {UNREADABLE}"))?;
    let tree =
        syn::parse_file(&text).map_err(|problem| format!("{path}: {UNPARSED}: {problem}"))?;
    let mut names = Names::default();
    names.visit_file(&tree);
    let mut found: Vec<(usize, &'static str)> = names
        .found
        .into_iter()
        .map(|line| (line, NAMES_IT))
        .collect();
    found.extend(
        comments_of(&text)
            .into_iter()
            .map(|line| (line, SPEAKS_OF_IT)),
    );
    found.sort_unstable();
    Ok(found)
}

/// Whether the check reads a file: a Rust file that is neither exempt nor a sample.
fn is_read(path: &str) -> bool {
    let exempt = EXEMPT.iter().any(|place| path.starts_with(place));
    path.ends_with(RUST_SUFFIX) && !path.starts_with(SAMPLES) && !exempt
}

/// Report every place a file points at the retired program, and fail where there is one or a file cannot be read.
fn main() -> ExitCode {
    let named: Vec<String> = std::env::args().skip(1).collect();
    let files = if named.is_empty() {
        let mut every = Vec::new();
        every_file(std::path::Path::new(RUST_FOLDER), &mut every);
        every
    } else {
        named
    };
    let (mut reported, mut unreadable) = (false, false);
    for path in files.iter().filter(|path| is_read(path)) {
        match places_of(path) {
            Ok(found) => {
                for (line, why) in found {
                    println!("{path}:{line}: {why}");
                    reported = true;
                }
            }
            Err(problem) => {
                eprintln!("{problem}");
                unreadable = true;
            }
        }
    }
    if unreadable {
        ExitCode::from(FAILED)
    } else if reported {
        ExitCode::from(REPORTED)
    } else {
        ExitCode::SUCCESS
    }
}
