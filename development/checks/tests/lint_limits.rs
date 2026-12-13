// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The check that limits only go down reports a limit raised and passes one lowered: the samples,
//! `data/lint_limits_before.toml` and `data/lint_limits_after.toml`, lower the lines and raise the arguments.

use std::process::ExitCode;

use llamatron_checks::lint_limits::run;
use llamatron_checks::REPORTED;

use crate::{read_with, ReaderOutput};

/// The samples, beside the tests.
const BEFORE: &str = "tests/data/lint_limits_before.toml";
const AFTER: &str = "tests/data/lint_limits_after.toml";
/// The limits the samples change.
const ARGUMENTS: &str = "too-many-arguments-threshold";
const LINES: &str = "too-many-lines-threshold";

/// The check, holding one sample against another.
fn checked(older: &str, newer: &str) -> ReaderOutput {
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    read_with(run, &[folder.join(older), folder.join(newer)])
}

/// A limit raised is reported and fails the check; the one lowered beside it is not reported.
#[test]
fn a_raised_limit_is_reported_and_a_lowered_one_is_not() {
    let output = checked(BEFORE, AFTER);
    let report = output.printed;
    assert_eq!(output.code, ExitCode::from(REPORTED));
    assert!(report.contains(ARGUMENTS), "{report}");
    assert!(!report.contains(LINES), "{report}");
}

/// Limits only lowered pass.
#[test]
fn limits_only_lowered_pass() {
    let output = checked(AFTER, AFTER);
    assert_eq!(output.code, ExitCode::SUCCESS);
    assert!(output.printed.is_empty());
}
