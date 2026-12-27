// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The tests that changed files need, by the lines of the plan's tests_for_code, and those a person asks for, each as a
//! filter of cargo-nextest.

use std::collections::BTreeSet;
use std::env;

use super::plan::CodeTests;
use crate::constants::test_plan::{ASKED_TESTS, EVERY_ASKED};

/// What every test is, as a filter.
pub(super) const EVERY_TEST: &str = "all()";

/// The words of the tests a person asks for.
pub(super) fn asked_words() -> Vec<String> {
    let words = env::var(ASKED_TESTS).unwrap_or_default();
    words.split_whitespace().map(str::to_string).collect()
}

/// Whether some words ask for every test.
pub(super) fn has_asked_for_every(words: &[String]) -> bool {
    words.iter().any(|word| word == EVERY_ASKED)
}

/// The tests that some changed files need: those of the nearest line that each file is under, or every test where no
/// line covers one of the files; none where no line names a test.
pub(super) fn needed_by(changed: &[String], lines: &[CodeTests]) -> Option<String> {
    let nearest: Option<Vec<&CodeTests>> = changed
        .iter()
        .map(|file| nearest_line(file, lines))
        .collect();
    match nearest {
        Some(found) => named_with(found.into_iter().flat_map(|line| &line.words)),
        None => Some(EVERY_TEST.to_string()),
    }
}

/// The line a file is under: the one of the longest path, where several contain it.
fn nearest_line<'plan>(file: &str, lines: &'plan [CodeTests]) -> Option<&'plan CodeTests> {
    let around = lines.iter().filter(|line| is_under(file, &line.path));
    around.max_by_key(|line| line.path.len())
}

/// The tests whose names contain one of some words; none where there is no word.
pub(super) fn named_with<'word>(words: impl IntoIterator<Item = &'word String>) -> Option<String> {
    let words: BTreeSet<&String> = words.into_iter().collect();
    let terms: Vec<String> = words
        .into_iter()
        .map(|word| format!("test(~{word})"))
        .collect();
    (!terms.is_empty()).then(|| terms.join(" | "))
}

/// Whether a path is a file or folder itself, or is in that folder.
pub(super) fn is_under(path: &str, folder: &str) -> bool {
    path.strip_prefix(folder)
        .is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
}
