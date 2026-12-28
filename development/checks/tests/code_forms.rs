// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The check of the forms the code never writes reports exactly the lines of its sample that define a macro, name a
//! function get_, write unsafe or write a number as text, and passes the unsafe of a file that calls the operating
//! system.

use std::path::Path;
use std::process::ExitCode;

use llamatron_checks::code_forms::run;
use llamatron_checks::REPORTED;

use crate::{marked_and_reported, read_with};

/// The sample, beside the tests, and one of the files that call the operating system, from the checks' folder.
const SAMPLE: &str = "tests/data/code_forms_sample.rs";
const CALLS_THE_SYSTEM: &str = "../../src/backend/src/audio/clock.rs";

/// A macro defined as an item or a statement, a getter named get_ on a type or a trait, unsafe in a block, a function,
/// an impl, a trait and a function's type, and a number written as text with or without a sign and a unit, in a
/// constant, a list of numbers or a macro's tokens, are reported; a bare getter, a get_ method called, a doc comment,
/// a text a call that presses keys or types gives, a whole number among a list's words, an ordinal, a license's name, a
/// class's identifier, a radix prefix and a chord's suffix pass.
#[test]
fn a_macro_a_get_getter_unsafe_outside_its_files_or_a_number_as_text_is_reported() {
    let (marked, reported) = marked_and_reported(run, SAMPLE, &[]);
    assert_eq!(reported, marked);
}

/// The sample's forms fail the check.
#[test]
fn a_form_the_code_never_writes_fails_the_check() {
    let sample = Path::new(env!("CARGO_MANIFEST_DIR")).join(SAMPLE);
    let output = read_with(run, &[sample]);
    assert_eq!(output.code, ExitCode::from(REPORTED));
}

/// The unsafe of a file that calls the operating system passes.
#[test]
fn unsafe_in_a_file_that_calls_the_system_passes() {
    let caller = Path::new(env!("CARGO_MANIFEST_DIR")).join(CALLS_THE_SYSTEM);
    let output = read_with(run, &[caller]);
    assert_eq!(output.printed, String::new());
    assert_eq!(output.code, ExitCode::SUCCESS);
}
