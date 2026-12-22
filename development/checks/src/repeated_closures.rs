// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The check for one closure written in several places: the same text of eight tokens or more in three or more places,
//! where a named function would be written once.
//!
//! Run with no arguments, it reads every Rust file of `src/` that holds no tests; with files named, each of them. It
//! prints each place of such a closure. A closure that only names a field or calls one method is shorter and passed
//! over. It reports, and fails nothing.

use std::process::ExitCode;

use quote::ToTokens;
use syn::spanned::Spanned;
use syn::ExprClosure;

use crate::accepted_findings::AcceptedFindings;
use crate::code_text::{code_line, token_count, CodePlace};
use crate::program_walk::{report_mode_exit_code, walk_program, CodeContext, CodeReader};
use crate::repeated_code::{RepeatRule, RepeatedCode};

/// The check's name in the table of accepted findings.
pub(crate) const CHECK: &str = "repeated-closures";
/// The fewest tokens of a closure worth a name.
const FEWEST_TOKENS: usize = 8;
/// How many places make a finding, and what the report says of each.
const REPEATED_CLOSURES: RepeatRule = RepeatRule {
    fewest_places: 3,
    said: "writes a closure other places write",
};

/// Each closure long enough to be named, by its text.
#[derive(Default)]
struct ClosureFinder {
    found: RepeatedCode,
}

impl CodeReader for ClosureFinder {
    fn read_closure(&mut self, context: &CodeContext<'_>, closure: &ExprClosure) {
        let tokens = closure.to_token_stream();
        if token_count(tokens.clone()) >= FEWEST_TOKENS {
            let span = closure.span();
            let text = code_line(tokens);
            let place = CodePlace::new(context.path, (span, span), &text);
            self.found.add(text, place);
        }
    }
}

/// Report every closure written in several places, and fail only where a file cannot be read.
pub fn run(arguments: &[String], report: &mut Vec<String>) -> ExitCode {
    let (finder, reading) = walk_program(arguments, |_| ClosureFinder::default());
    let mut accepted = AcceptedFindings::new(CHECK);
    finder
        .found
        .in_files(arguments)
        .report(&REPEATED_CLOSURES, &mut accepted, report);
    accepted.report_unused(arguments, report);
    report_mode_exit_code(reading)
}
