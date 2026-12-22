// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The check that limits only go down reports a limit raised or taken out and passes one lowered: of the samples,
//! `data/lint_limits_after.toml` lowers the lines and raises the arguments of `data/lint_limits_before.toml`, and
//! `data/lint_limits_removed.toml` takes the arguments out.

use std::process::ExitCode;

use llamatron_checks::lint_limits::run;
use llamatron_checks::REPORTED;

use crate::{read_with, ReaderOutput};

/// The samples, beside the tests.
const BEFORE: &str = "tests/data/lint_limits_before.toml";
const AFTER: &str = "tests/data/lint_limits_after.toml";
const REMOVED: &str = "tests/data/lint_limits_removed.toml";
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

/// A limit taken out is reported as one raised is, since nothing then holds its crate's functions.
#[test]
fn a_limit_taken_out_is_reported() {
    let output = checked(BEFORE, REMOVED);
    let report = output.printed;
    assert_eq!(output.code, ExitCode::from(REPORTED), "{report}");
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
