// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The check of named values reports exactly the lines of a sample of Rust that type a value in place: each sample
//! beside the tests marks each such line with the comment `flagged`.
#![expect(clippy::expect_used, reason = "a test's helpers fail as the test does")]

use std::path::{Path, PathBuf};

use llamatron_checks::named_values::run;

use crate::read_with;

/// The samples, beside the tests: one of every kind of value, and those of the texts passed to calls and of `let`,
/// which the check reads as code only outside the tests' folders.
const SAMPLE: &str = "tests/data/named_values_sample.rs";
const CALLS_SAMPLE: &str = "tests/data/worded_calls_sample.rs";
const LETS_SAMPLE: &str = "tests/data/named_lets_sample.rs";
/// A sample's copy, in its own folder inside the system's temporary folder: code outside the tests, a file of tests
/// beside the code it tests, and a file of the folder of a crate's tests' helpers.
const COPY: &str = "sample.rs";
const TESTS_FILE_COPY: &str = "sample_tests.rs";
const TESTING_FOLDER_COPY: &str = "testing/sample.rs";
/// The mark of a line the check must report, and how the mark begins of one that it must report in a test file too.
const FLAGGED_MARK: &str = "// flagged";
const FLAGGED_EVERYWHERE_MARK: &str = "// flagged everywhere";
/// How the check writes a report's place: the path, a colon, the line and a colon.
const PLACE_SEPARATOR: char = ':';

/// A sample beside the tests, by its path from the crate.
fn sample_path(sample: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join(sample)
}

/// The numbers of a sample's lines with a mark of ones the check must report.
fn marked_lines(sample: &Path, mark: &str) -> Vec<usize> {
    let text = std::fs::read_to_string(sample).expect("the sample reads");
    let marked = text
        .lines()
        .enumerate()
        .filter(|(_, line)| line.contains(mark));
    marked.map(|(place, _)| place + 1).collect()
}

/// The numbers of the lines the check reports in a file.
fn reported_lines(file: &Path) -> Vec<usize> {
    let printed = read_with(run, &[file]).printed;
    let places = printed
        .lines()
        .filter_map(|line| line.split(PLACE_SEPARATOR).nth(1));
    places.filter_map(|number| number.parse().ok()).collect()
}

/// The check reports the sample's marked lines and no other.
#[test]
fn exactly_the_marked_lines_are_reported() {
    let sample = sample_path(SAMPLE);
    assert_eq!(reported_lines(&sample), marked_lines(&sample, FLAGGED_MARK));
}

/// The check reports a sample's lines with a mark and no other, read from a copy at a path in a folder named for this
/// crate inside the system's temporary folder, one folder for each sample.
fn reports_marked_lines_of_copy(sample: &str, copy: &str, mark: &str) {
    let sample = sample_path(sample);
    let name = sample.file_stem().expect("the sample has a name");
    let folder = std::env::temp_dir().join(env!("CARGO_PKG_NAME")).join(name);
    let copy = folder.join(copy);
    let copy_folder = copy.parent().expect("the copy is in a folder");
    std::fs::create_dir_all(copy_folder).expect("the copy's folder is made");
    std::fs::copy(&sample, &copy).expect("the sample is copied");
    let reported = reported_lines(&copy);
    std::fs::remove_dir_all(&folder).expect("the copy's folder is removed");
    assert_eq!(reported, marked_lines(&sample, mark), "{}", copy.display());
}

/// Outside the tests, a text with a space or a capital passed to a call is reported, and a bug's report is not; in a
/// test file only a name is.
#[test]
fn worded_texts_passed_to_calls_are_reported_outside_the_tests() {
    for (copy, mark) in [
        (COPY, FLAGGED_MARK),
        (TESTS_FILE_COPY, FLAGGED_EVERYWHERE_MARK),
        (TESTING_FOLDER_COPY, FLAGGED_EVERYWHERE_MARK),
    ] {
        reports_marked_lines_of_copy(CALLS_SAMPLE, copy, mark);
    }
}

/// A `let` names a plain value only in a test: a test file, a module built for tests or a `#[test]` function.
#[test]
fn a_let_names_a_value_only_in_a_test() {
    reports_marked_lines_of_copy(LETS_SAMPLE, COPY, FLAGGED_MARK);
}
