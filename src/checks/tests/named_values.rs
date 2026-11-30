// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The check of named values reports exactly the lines of a sample of Rust that type a value in place: each sample
//! beside the tests marks each such line with the comment `flagged`.
#![expect(clippy::expect_used, reason = "a test's helpers fail as the test does")]

use std::path::{Path, PathBuf};
use std::process::Command;

/// The samples, beside the tests: one of every kind of value, and one of the texts passed to calls, which the check
/// reads only outside the tests' folders.
const SAMPLE: &str = "tests/data/named_values_sample.rs";
const CALLS_SAMPLE: &str = "tests/data/worded_calls_sample.rs";
/// The calls' sample's copy, in a folder named for this crate inside the system's temporary folder.
const CALLS_COPY: &str = "sample.rs";
/// The mark of a line the check must report, and the check, as the build makes it.
const FLAGGED_MARK: &str = "// flagged";
const CHECK: &str = env!("CARGO_BIN_EXE_check-named-values");
/// How the check writes a report's place: the path, a colon, the line and a colon.
const PLACE_SEPARATOR: char = ':';

/// A sample beside the tests, by its path from the crate.
fn sample_path(sample: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join(sample)
}

/// The numbers of a sample's lines marked as ones the check must report.
fn marked_lines(sample: &Path) -> Vec<usize> {
    let text = std::fs::read_to_string(sample).expect("the sample reads");
    let marked = text
        .lines()
        .enumerate()
        .filter(|(_, line)| line.contains(FLAGGED_MARK));
    marked.map(|(place, _)| place + 1).collect()
}

/// The numbers of the lines the check reports in a file.
fn reported_lines(file: &Path) -> Vec<usize> {
    let output = Command::new(CHECK)
        .arg(file)
        .output()
        .expect("the check runs");
    let printed = String::from_utf8_lossy(&output.stdout).to_string();
    let places = printed
        .lines()
        .filter_map(|line| line.split(PLACE_SEPARATOR).nth(1));
    places.filter_map(|number| number.parse().ok()).collect()
}

/// The check reports the sample's marked lines and no other.
#[test]
fn exactly_the_marked_lines_are_reported() {
    let sample = sample_path(SAMPLE);
    assert_eq!(reported_lines(&sample), marked_lines(&sample));
}

/// Outside the tests, a text with a space or a capital passed to a call is reported, and a bug's report is not.
#[test]
fn worded_texts_passed_to_calls_are_reported() {
    let sample = sample_path(CALLS_SAMPLE);
    let folder = std::env::temp_dir().join(env!("CARGO_PKG_NAME"));
    std::fs::create_dir_all(&folder).expect("the copy's folder is made");
    let copy = folder.join(CALLS_COPY);
    std::fs::copy(&sample, &copy).expect("the sample is copied");
    let reported = reported_lines(&copy);
    std::fs::remove_dir_all(&folder).expect("the copy's folder is removed");
    assert_eq!(reported, marked_lines(&sample));
}
