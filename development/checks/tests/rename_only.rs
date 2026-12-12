// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A change that only renames things, or moves a line break, is told from one that changes what the code does. Each
//! sample is a pair of files beside the tests: the code before a change, and after it.

use llamatron_checks::rename_only::is_rename_only;

/// The samples, each a function before a change and after it: getters renamed with a line break moved, a number and
/// a text changed, and the logic changed.
const RENAMED: RenameSample = RenameSample {
    before: "tests/data/rename_only_renamed_before.rs",
    after: "tests/data/rename_only_renamed_after.rs",
};
const VALUE_CHANGED: RenameSample = RenameSample {
    before: "tests/data/rename_only_value_before.rs",
    after: "tests/data/rename_only_value_after.rs",
};
const LOGIC_CHANGED: RenameSample = RenameSample {
    before: "tests/data/rename_only_logic_before.rs",
    after: "tests/data/rename_only_logic_after.rs",
};
/// What a test says of a sample that cannot be read.
const SAMPLE_READS: &str = "the sample reads";

/// A sample's two files, by their paths in the crate.
struct RenameSample {
    before: &'static str,
    after: &'static str,
}

/// The lines of one file of a sample.
fn file_lines(file: &str) -> std::io::Result<Vec<String>> {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(file);
    let text = std::fs::read_to_string(path)?;
    Ok(text.lines().map(str::to_string).collect())
}

/// Whether a sample's change, from its file before to its file after, only renames.
fn sample_is_rename_only(sample: &RenameSample) -> std::io::Result<bool> {
    let before = file_lines(sample.before)?;
    let after = file_lines(sample.after)?;
    Ok(is_rename_only(&before, &after))
}

#[test]
fn renamed_getters_and_a_moved_line_break_are_only_a_rename() {
    assert!(sample_is_rename_only(&RENAMED).expect(SAMPLE_READS));
}

#[test]
fn a_changed_number_or_text_is_more_than_a_rename() {
    assert!(!sample_is_rename_only(&VALUE_CHANGED).expect(SAMPLE_READS));
}

#[test]
fn changed_logic_is_more_than_a_rename() {
    assert!(!sample_is_rename_only(&LOGIC_CHANGED).expect(SAMPLE_READS));
}

#[test]
fn an_added_or_removed_comment_is_no_change_to_the_code() {
    let nothing: Vec<String> = Vec::new();
    let comment = vec!["    /// The scale's root.".to_string()];
    assert!(is_rename_only(&nothing, &comment));
    assert!(is_rename_only(&comment, &nothing));
}

#[test]
fn new_code_is_more_than_a_rename() {
    let nothing_removed: Vec<String> = Vec::new();
    let added = file_lines(RENAMED.after).expect(SAMPLE_READS);
    assert!(!is_rename_only(&nothing_removed, &added));
}
