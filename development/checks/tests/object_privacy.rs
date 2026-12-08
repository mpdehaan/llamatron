// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The object privacy check reports exactly the lines of its samples that offer or use a door to a setting by its name:
//! outside the model, a read or a write by name; inside it, a public door on an object already moved. Each sample marks
//! each such line with the comment `flagged`.

use std::process::Command;

/// The samples, beside the tests: one outside the model and one inside it; the mark of a line the check must report;
/// and the check, as the build makes it.
const OUTSIDE_SAMPLE: &str = "tests/data/object_privacy_sample.rs";
const MODEL_SAMPLE: &str = "tests/data/object_privacy/src/model/objects_sample.rs";
const FLAGGED_MARK: &str = "// flagged";
const CHECK: &str = env!("CARGO_BIN_EXE_check-object-privacy");
/// How the check writes a report's place: the path, a colon, the line and a colon.
const PLACE_SEPARATOR: char = ':';

/// The lines a sample marks, and the lines the check reports of it, each in order.
#[cfg(test)]
fn marked_and_reported(sample: &str) -> (Vec<usize>, Vec<usize>) {
    let sample = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(sample);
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
    (marked, reported)
}

/// Outside the model, the check reports each read and write by a setting's name, and passes a typed read.
#[test]
fn a_read_or_write_by_name_outside_the_model_is_reported() {
    let (marked, reported) = marked_and_reported(OUTSIDE_SAMPLE);
    assert_eq!(reported, marked);
}

/// Inside the model, the check reports each public door of an object already moved, and passes a private door and a
/// door of an object not yet moved.
#[test]
fn a_public_door_of_a_moved_object_is_reported() {
    let (marked, reported) = marked_and_reported(MODEL_SAMPLE);
    assert_eq!(reported, marked);
}
