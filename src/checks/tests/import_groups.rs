// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The check of import groups reports exactly the lines of a sample of Rust whose `use` lines break the blocks or
//! take a name through a parent module that only imports it: each sample marks each such line with the comment
//! `flagged`.

use std::path::{Path, PathBuf};
use std::process::Command;

/// The samples, beside the tests: one of blocks, and one file beside its parent module; the mark of a line the check
/// must report; and the check, as the build makes it.
const SAMPLE: &str = "tests/data/import_groups_sample.rs";
const CHILD_SAMPLE: &str = "tests/data/import_parent_sample/child.rs";
const FLAGGED_MARK: &str = "// flagged";
const CHECK: &str = env!("CARGO_BIN_EXE_check-import-groups");
/// How the check writes a report's place: the path, a colon, the line and a colon.
const PLACE_SEPARATOR: char = ':';

/// The check reports the sample's marked lines and no other.
#[test]
fn exactly_the_marked_lines_are_reported() {
    let marked = marked_lines(SAMPLE).expect("the sample reads");
    let reported = reported_lines(SAMPLE).expect("the check runs");
    assert_eq!(reported, marked);
}

/// The check reports each line of a file that takes a name its parent module only imports, and passes a name the
/// parent defines or hands on.
#[test]
fn a_name_the_parent_only_imports_is_reported() {
    let marked = marked_lines(CHILD_SAMPLE).expect("the sample reads");
    let reported = reported_lines(CHILD_SAMPLE).expect("the check runs");
    assert_eq!(reported, marked);
}

/// Where a sample is, beside the tests.
fn sample_path(sample: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join(sample)
}

/// The lines a sample marks for the check to report, in order.
fn marked_lines(sample: &str) -> std::io::Result<Vec<usize>> {
    let text = std::fs::read_to_string(sample_path(sample))?;
    let lines = text.lines().enumerate();
    let marked = lines.filter(|(_, line)| line.contains(FLAGGED_MARK));
    Ok(marked.map(|(place, _)| place + 1).collect())
}

/// The lines the check reports of a sample, in order.
fn reported_lines(sample: &str) -> std::io::Result<Vec<usize>> {
    let output = Command::new(CHECK).arg(sample_path(sample)).output()?;
    let printed = String::from_utf8_lossy(&output.stdout);
    let places = printed
        .lines()
        .filter_map(|line| line.split(PLACE_SEPARATOR).nth(1));
    let mut reported: Vec<usize> = places.filter_map(|number| number.parse().ok()).collect();
    reported.sort_unstable();
    Ok(reported)
}
