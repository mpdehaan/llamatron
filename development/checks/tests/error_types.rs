// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The check that a function that can fail returns its crate's error type reports exactly the lines of its sample that
//! fail with a text or convert an error the same way in three or more places, and fails on them.

use std::path::Path;
use std::process::ExitCode;

use llamatron_checks::error_types::run;
use llamatron_checks::REPORTED;

use crate::{marked_and_reported, read_with};

/// The sample, beside the tests, from the checks' folder.
const SAMPLE: &str = "tests/data/error_types_sample.rs";

/// A function, a method of a trait and an alias that fail with a String or a &str are reported, and each place of a
/// map_err written the same three times; a window command, a test's function, a function that fails with an error
/// type and a conversion written once pass.
#[test]
fn a_text_error_or_a_conversion_written_three_times_is_reported() {
    let (marked, reported) = marked_and_reported(run, SAMPLE, &[]);
    assert_eq!(reported, marked);
}

/// The sample's findings fail the check.
#[test]
fn a_text_error_fails_the_check() {
    let sample = Path::new(env!("CARGO_MANIFEST_DIR")).join(SAMPLE);
    let output = read_with(run, &[sample]);
    assert_eq!(output.code, ExitCode::from(REPORTED));
}
