// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The check that limits only go down reports a limit raised and passes one lowered: the samples,
//! `data/lint_limits_before.toml` and `data/lint_limits_after.toml`, lower the lines and raise the arguments.

use std::process::{Command, Output};

/// The samples, beside the tests, and the check, as the build makes it.
const BEFORE: &str = "tests/data/lint_limits_before.toml";
const AFTER: &str = "tests/data/lint_limits_after.toml";
const CHECK: &str = env!("CARGO_BIN_EXE_check-lint-limits");
/// The limits the samples change, and the exit code of a check that reported something.
const ARGUMENTS: &str = "too-many-arguments-threshold";
const LINES: &str = "too-many-lines-threshold";
const REPORTED: i32 = 1;

/// The check, holding one sample against another.
fn checked(older: &str, newer: &str) -> std::io::Result<Output> {
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    Command::new(CHECK)
        .arg(folder.join(older))
        .arg(folder.join(newer))
        .output()
}

/// A limit raised is reported and fails the check; the one lowered beside it is not reported.
#[test]
fn a_raised_limit_is_reported_and_a_lowered_one_is_not() {
    let output = checked(BEFORE, AFTER).expect("the check runs");
    let report = String::from_utf8_lossy(&output.stdout);
    assert_eq!(output.status.code(), Some(REPORTED));
    assert!(report.contains(ARGUMENTS), "{report}");
    assert!(!report.contains(LINES), "{report}");
}

/// Limits only lowered pass.
#[test]
fn limits_only_lowered_pass() {
    let output = checked(AFTER, AFTER).expect("the check runs");
    assert!(output.status.success());
    assert!(output.stdout.is_empty());
}
