// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The check that no two types share a name reports exactly the lines of a pair of samples whose struct, enum or
//! trait shares its name with another, at any depth and in a test module too, and no alias or name declared once: the
//! samples, `data/type_names_sample.rs` and `data/type_names_other.rs`, mark each such line with the comment
//! `flagged`.

use std::path::{Path, PathBuf};

use llamatron_checks::type_names::run;

use crate::read_with;

/// The pair of samples, beside the tests; and the mark of a line the check must report.
const SAMPLES: [&str; 2] = [
    "tests/data/type_names_sample.rs",
    "tests/data/type_names_other.rs",
];
const FLAGGED_MARK: &str = "// flagged";
/// How the check writes a report's place: the path, a colon, the line and a colon.
const PLACE_SEPARATOR: char = ':';

/// The marked lines of a sample's text, as the check writes their places.
fn marked_places(sample: &Path, text: &str) -> Vec<(String, usize)> {
    let path = sample.display().to_string();
    text.lines()
        .enumerate()
        .filter(|(_, line)| line.contains(FLAGGED_MARK))
        .map(|(place, _)| (path.clone(), place + 1))
        .collect()
}

/// The check reports the samples' marked lines and no other.
#[test]
fn exactly_the_marked_lines_are_reported() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR"));
    let samples: Vec<PathBuf> = SAMPLES.iter().map(|sample| folder.join(sample)).collect();
    let mut marked = Vec::new();
    for sample in &samples {
        let text = std::fs::read_to_string(sample).expect("the sample reads");
        marked.extend(marked_places(sample, &text));
    }
    marked.sort_unstable();
    let output = read_with(run, &samples);
    let mut reported: Vec<(String, usize)> = output
        .printed
        .lines()
        .filter_map(|line| {
            let mut parts = line.split(PLACE_SEPARATOR);
            let path = parts.next()?.to_string();
            Some((path, parts.next()?.parse().ok()?))
        })
        .collect();
    reported.sort_unstable();
    assert_eq!(reported, marked);
}
