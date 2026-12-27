// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Every test of the checks crate's tests/ folder, one program, each file a module.

use std::path::Path;
use std::process::ExitCode;

/// What a reader says of the files and options it is given: its report, a line a finding, and how it ends.
pub(crate) struct ReaderOutput {
    pub(crate) printed: String,
    pub(crate) code: ExitCode,
}

/// A reader's run, as each reader module offers it.
pub(crate) type Reader = fn(&[String], &mut Vec<String>) -> ExitCode;

/// What a reader says of the files and options given, as llamatron-helper runs it.
pub(crate) fn read_with<P: AsRef<Path>>(reader: Reader, arguments: &[P]) -> ReaderOutput {
    let arguments: Vec<String> = arguments
        .iter()
        .map(|argument| argument.as_ref().display().to_string())
        .collect();
    let mut report = Vec::new();
    let code = reader(&arguments, &mut report);
    ReaderOutput {
        printed: report.join("\n"),
        code,
    }
}

/// The mark of a sample's line a reader must report, and how a reader writes a report's place: the path, a colon, the
/// line and a colon.
const FLAGGED_MARK: &str = "// flagged";
const PLACE_SEPARATOR: char = ':';

/// A sample's marked lines, and the lines a reader reports of it, run with the options given before it.
#[cfg(test)]
pub(crate) fn marked_and_reported(
    reader: Reader,
    sample: &str,
    options: &[&str],
) -> (Vec<usize>, Vec<usize>) {
    let sample = Path::new(env!("CARGO_MANIFEST_DIR")).join(sample);
    let text = std::fs::read_to_string(&sample).expect("the sample reads");
    let marked: Vec<usize> = text
        .lines()
        .enumerate()
        .filter(|(_, line)| line.contains(FLAGGED_MARK))
        .map(|(place, _)| place + 1)
        .collect();
    let mut arguments: Vec<String> = options.iter().map(|option| option.to_string()).collect();
    arguments.push(sample.display().to_string());
    let mut reported: Vec<usize> = read_with(reader, &arguments)
        .printed
        .lines()
        .filter_map(|line| line.split(PLACE_SEPARATOR).nth(1))
        .filter_map(|number| number.parse().ok())
        .collect();
    reported.sort_unstable();
    (marked, reported)
}

mod chains;
mod code_forms;
mod crate_lines;
mod dead_code;
mod error_types;
mod import_groups;
mod import_sorting;
mod lint_limits;
mod named_values;
mod object_privacy;
mod preludes;
mod rename_only;
mod repeated_code;
mod retired_names;
mod setting_keys;
mod sound_outputs;
mod touched_functions;
mod type_names;
mod unused_items;
