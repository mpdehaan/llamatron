// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The check of shared keys reports exactly the bindings of a sample key table that repeat an earlier class's: the
//! sample, `data/shared_keys_sample.rs`, marks each such line with the comment `flagged`.

use std::process::Command;

/// The sample, beside the tests; the mark of a line the check must report; and the check, as the build makes it.
const SAMPLE: &str = "tests/data/shared_keys_sample.rs";
const FLAGGED_MARK: &str = "// flagged";
const CHECK: &str = env!("CARGO_BIN_EXE_check-shared-keys");
/// How the check writes a report's place: the path, a colon, the line and a colon.
const PLACE_SEPARATOR: char = ':';

/// A second file of the sample table, as another area's, which copies a binding of the first.
const OTHER_AREA: &str = "tests/data/shared_keys_other_area.rs";

/// Each marked line of some files, as the check writes a report's place: the file's path and the line.
fn marked_places(files: &[std::path::PathBuf]) -> std::io::Result<Vec<(String, usize)>> {
    let mut marked = Vec::new();
    for file in files {
        let text = std::fs::read_to_string(file)?;
        let path = file.to_string_lossy().to_string();
        let lines = text.lines().enumerate();
        let flagged = lines.filter(|(_, line)| line.contains(FLAGGED_MARK));
        marked.extend(flagged.map(|(place, _)| (path.clone(), place + 1)));
    }
    marked.sort();
    Ok(marked)
}

/// What the check said of some files: the places it reported, and whether it failed.
struct Reported {
    places: Vec<(String, usize)>,
    failed: bool,
}

/// What the check says of some files read together.
fn reported(files: &[std::path::PathBuf]) -> std::io::Result<Reported> {
    let output = Command::new(CHECK).args(files).output()?;
    let mut places = Vec::new();
    for line in String::from_utf8_lossy(&output.stdout).lines() {
        if let Some(place) = place_of(line) {
            places.push(place);
        }
    }
    places.sort();
    Ok(Reported {
        places,
        failed: !output.status.success(),
    })
}

/// A report's place: the path before its first colon and the line number after it.
fn place_of(line: &str) -> Option<(String, usize)> {
    let (path, rest) = line.split_once(PLACE_SEPARATOR)?;
    let (number, _) = rest.split_once(PLACE_SEPARATOR)?;
    Some((path.to_string(), number.parse().ok()?))
}

/// The check reports the sample's copied bindings and no other, and fails for them.
#[test]
fn exactly_the_copied_bindings_are_reported() {
    let sample = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(SAMPLE);
    let files = [sample];
    let said = reported(&files).expect("the check runs");
    assert_eq!(
        said.places,
        marked_places(&files).expect("the sample reads")
    );
    assert!(said.failed);
}

/// Read together, the table's files are one table: a binding of one area's file copied in another's is reported too.
#[test]
fn a_binding_copied_into_another_areas_file_is_reported() {
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let files = [folder.join(SAMPLE), folder.join(OTHER_AREA)];
    let said = reported(&files).expect("the check runs");
    assert_eq!(
        said.places,
        marked_places(&files).expect("the samples read")
    );
    assert!(said.failed);
}
