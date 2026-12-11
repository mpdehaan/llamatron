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

mod chains;
mod import_groups;
mod lint_limits;
mod named_values;
mod object_privacy;
mod page_drawing;
mod preludes;
mod rename_only;
mod retired_names;
mod shared_keys;
mod touched_functions;
mod type_names;
mod unused_items;
