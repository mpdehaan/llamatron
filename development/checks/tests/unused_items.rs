// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The check of unused public items reports exactly the public items of a sample that nothing else names, counting
//! names inside macros and inline format arguments as uses: the sample, `data/unused_items_sample.rs`, marks each
//! such item's line with the comment `flagged`.

use std::process::Command;

/// The sample, beside the tests; the mark of a line the check must report; and the check, as the build makes it.
const SAMPLE: &str = "tests/data/unused_items_sample.rs";
const FLAGGED_MARK: &str = "// flagged";
const CHECK: &str = env!("CARGO_BIN_EXE_check-unused-items");
/// How the check writes a report's place: the path, a colon, the line and a colon.
const PLACE_SEPARATOR: char = ':';

/// The check reports the sample's marked lines and no other.
#[test]
fn exactly_the_unused_public_items_are_reported() {
    let sample = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(SAMPLE);
    let text = std::fs::read_to_string(&sample).expect("the sample reads");
    let marked: Vec<usize> = text
        .lines()
        .enumerate()
        .filter(|(_, line)| line.contains(FLAGGED_MARK))
        .map(|(place, _)| place + 1)
        .collect();
    let output = Command::new(CHECK)
        .arg(&sample)
        .output()
        .expect("the check runs");
    let mut reported: Vec<usize> = String::from_utf8_lossy(&output.stdout)
        .lines()
        .filter_map(|line| line.split(PLACE_SEPARATOR).nth(1))
        .filter_map(|number| number.parse().ok())
        .collect();
    reported.sort_unstable();
    assert_eq!(reported, marked);
}
