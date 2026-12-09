// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The check of how pages draw reports exactly the lines of a sample page that counts characters, aligns text with a
//! format or writes a box character, and of a sample widget only those that count characters: each sample,
//! `data/page_drawing_sample.rs` and `data/page_drawing_widget_sample.rs`, marks each such line with the comment
//! `flagged`.

use std::path::PathBuf;

use llamatron_checks::page_drawing::run;

use crate::read_with;

/// The samples, beside the tests; and the mark of a line the check must report.
const PAGE_SAMPLE: &str = "tests/data/page_drawing_sample.rs";
const WIDGET_SAMPLE: &str = "tests/data/page_drawing_widget_sample.rs";
const FLAGGED_MARK: &str = "// flagged";
/// The option that reads the files named as widgets.
const WIDGETS_FLAG: &str = "--widgets";
/// How the check writes a report's place: the path, a colon, the line and a colon.
const PLACE_SEPARATOR: char = ':';

/// A sample's marked lines, and the lines the check reports of it, run with the options given before it; or why the
/// sample could not be read or the check run.
fn marked_and_reported(
    sample: &str,
    options: &[&str],
) -> std::io::Result<(Vec<usize>, Vec<usize>)> {
    let sample = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(sample);
    let text = std::fs::read_to_string(&sample)?;
    let marked: Vec<usize> = text
        .lines()
        .enumerate()
        .filter(|(_, line)| line.contains(FLAGGED_MARK))
        .map(|(place, _)| place + 1)
        .collect();
    let mut arguments: Vec<PathBuf> = options.iter().map(PathBuf::from).collect();
    arguments.push(sample);
    let mut reported: Vec<usize> = read_with(run, &arguments)
        .printed
        .lines()
        .filter_map(|line| line.split(PLACE_SEPARATOR).nth(1))
        .filter_map(|number| number.parse().ok())
        .collect();
    reported.sort_unstable();
    Ok((marked, reported))
}

/// The check reports the page sample's marked lines and no other.
#[test]
fn exactly_the_marked_lines_are_reported() {
    let (marked, reported) = marked_and_reported(PAGE_SAMPLE, &[]).expect("the sample is checked");
    assert_eq!(reported, marked);
}

/// A widget is held to measuring in cells alone: its padding and its boxes go unreported, a character count does not.
#[test]
fn a_widget_is_held_to_cell_widths_alone() {
    let (marked, reported) =
        marked_and_reported(WIDGET_SAMPLE, &[WIDGETS_FLAG]).expect("the sample is checked");
    assert_eq!(reported, marked);
}
