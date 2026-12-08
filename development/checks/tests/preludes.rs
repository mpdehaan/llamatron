// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The check of a crate's prelude reports exactly the lines of a sample crate that break it: a prelude name too few of
//! the crate's files use, and a file that takes a prelude name by its own path. The sample marks each such line with
//! the comment `flagged`.

use std::path::Path;

use llamatron_checks::preludes::prelude_breaks;

/// The sample crate's files, beside the tests, and the mark of a line the check must report.
const SAMPLE_FILES: [&str; 4] = [
    "tests/data/prelude_sample/src/prelude.rs",
    "tests/data/prelude_sample/src/takes_the_prelude.rs",
    "tests/data/prelude_sample/src/takes_its_own_path.rs",
    "tests/data/prelude_sample/src/takes_neither.rs",
];
const FLAGGED_MARK: &str = "// flagged";

/// The check reports the sample's marked lines and no other.
#[test]
fn a_rare_prelude_name_and_a_name_taken_by_its_own_path_are_reported() {
    let files: Vec<String> = SAMPLE_FILES.iter().map(|file| sample_path(file)).collect();
    let mut reported: Vec<(String, usize)> = prelude_breaks(&files)
        .into_iter()
        .map(|(path, line, _)| (path, line))
        .collect();
    reported.sort();
    let mut marked = Vec::new();
    for path in &files {
        let text = std::fs::read_to_string(path).expect("the sample reads");
        let lines = text
            .lines()
            .enumerate()
            .filter(|(_, line)| line.ends_with(FLAGGED_MARK));
        marked.extend(lines.map(|(place, _)| (path.clone(), place + 1)));
    }
    marked.sort();
    assert_eq!(reported, marked);
}

/// Where a sample file is, beside the tests.
fn sample_path(sample: &str) -> String {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join(sample)
        .to_string_lossy()
        .to_string()
}
