// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The check of touched functions reports exactly the functions of a sample of Rust that break S4's and S8's numbers:
//! the sample, `data/touched_functions_sample.rs`, marks the first line of each with the comment `flagged`.

use std::process::Command;

/// The sample, beside the tests; the mark of a function the check must report; and the check, as the build makes it.
const SAMPLE: &str = "tests/data/touched_functions_sample.rs";
const FLAGGED_MARK: &str = "// flagged";
const CHECK: &str = env!("CARGO_BIN_EXE_check-touched-functions");
/// How the check writes a report's place: the path, a colon, the line and a colon.
const PLACE_SEPARATOR: char = ':';

/// The check reports the sample's marked functions, once each, and no other.
#[test]
fn exactly_the_marked_functions_are_reported() {
    let sample = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(SAMPLE);
    let text = std::fs::read_to_string(&sample).expect("the sample reads");
    let marked = text
        .lines()
        .enumerate()
        .filter(|(_, line)| line.contains(FLAGGED_MARK));
    let marked: Vec<usize> = marked.map(|(place, _)| place + 1).collect();
    let output = Command::new(CHECK)
        .arg(&sample)
        .output()
        .expect("the check runs");
    let printed = String::from_utf8_lossy(&output.stdout).to_string();
    let places = printed
        .lines()
        .filter_map(|line| line.split(PLACE_SEPARATOR).nth(1));
    let reported: Vec<usize> = places.filter_map(|number| number.parse().ok()).collect();
    assert_eq!(reported, marked, "{printed}");
}
