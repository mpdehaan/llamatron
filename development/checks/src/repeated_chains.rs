// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The check for one run of a chain's calls written in several places, where a method of the type the run starts from
//! would be written once: two or more calls in a row of the program's own methods, by their names, in three or more
//! places; and any other two or more calls in a row, by their text with their arguments, in five or more.
//!
//! Run with no arguments, it reads every Rust file of `src/` that holds no tests; with files named, each of them. It
//! prints each place of such a run. A method sharing its name with a standard one counts as a standard one, since the
//! syntax tree does not say whose it is. Passed over are a declaration's calls (those of a constant or a static, and
//! those that each give back the value they are called on, as `.short(...).error_text(...)`), and, among the runs of
//! standard methods, one given a closure and one with a step of a walk over a data structure, which is an idiom
//! already. It reports, and fails nothing.

use std::process::ExitCode;

use quote::ToTokens;
use syn::ExprMethodCall;

use crate::accepted_findings::AcceptedFindings;
use crate::chains::{calls_in_order, takes_closure};
use crate::code_text::{code_line, CodePlace};
use crate::program_walk::{
    report_mode_exit_code, walk_program, CodeContext, CodeReader, ProgramNames,
};
use crate::repeated_code::{RepeatRule, RepeatedCode};
use crate::rust_names;

/// The check's name in the table of accepted findings.
pub(crate) const CHECK: &str = "repeated-chains";
/// How many places make a finding of each kind of run, and what the report says of each.
const OWN_RUNS: RepeatRule = RepeatRule {
    fewest_places: 3,
    said: "chains the program's own calls as other places do, work for a method of the first call's type",
};
const TEXT_RUNS: RepeatRule = RepeatRule {
    fewest_places: 5,
    said: "chains calls written the same in other places",
};
/// The fewest calls in a row that make a run.
const FEWEST_CALLS: usize = 2;

/// Each run of calls: of the program's own by their names, and of any others by their text.
struct RunFinder {
    names: ProgramNames,
    own: RepeatedCode,
    texts: RepeatedCode,
}

impl RunFinder {
    /// Add a run of calls, unless it is one that says nothing worth a name.
    fn add_run(&mut self, path: &str, calls: &[&ExprMethodCall]) {
        let [first, .., last] = calls else {
            return;
        };
        let span = (first.method.span(), last.paren_token.span.close());
        if calls.iter().all(|call| self.is_own(call)) {
            let shown: String = calls.iter().map(|call| own_call(call)).collect();
            let place = CodePlace::new(path, span, &shown);
            if !calls.iter().all(|call| self.is_modifier(call)) {
                self.own.add(shown, place);
            }
        } else if !calls
            .iter()
            .any(|call| takes_closure(call) || is_walking(call))
        {
            let text: String = calls.iter().map(|call| call_text(call)).collect();
            let place = CodePlace::new(path, span, &text);
            self.texts.add(text, place);
        }
    }

    fn is_own(&self, call: &ExprMethodCall) -> bool {
        self.names.is_own_method(&call.method.to_string())
    }

    /// Whether a call gives back the value it is called on, changed, as each call of a declaration does.
    fn is_modifier(&self, call: &ExprMethodCall) -> bool {
        self.names.is_modifier(&call.method.to_string())
    }
}

impl CodeReader for RunFinder {
    fn read_chain(&mut self, context: &CodeContext<'_>, last: &ExprMethodCall) {
        let calls = calls_in_order(last);
        if context.in_constant {
            return;
        }
        for start in 0..calls.len() {
            for end in start + FEWEST_CALLS..=calls.len() {
                self.add_run(context.path, &calls[start..end]);
            }
        }
    }
}

/// Whether a call is a step of a walk over a data structure.
fn is_walking(call: &ExprMethodCall) -> bool {
    let name = call.method.to_string();
    [
        &rust_names::WALK_STARTS[..],
        &rust_names::PASSING_STEPS,
        &rust_names::GATHERING_STEPS,
    ]
    .iter()
    .any(|names| names.contains(&name.as_str()))
}

/// A call of the program's own method as a run of them is named, its arguments left out.
fn own_call(call: &ExprMethodCall) -> String {
    format!(".{}()", call.method)
}

/// A call as its source writes it, its types and arguments with it.
fn call_text(call: &ExprMethodCall) -> String {
    let mut tokens = call.dot_token.to_token_stream();
    call.method.to_tokens(&mut tokens);
    call.turbofish.to_tokens(&mut tokens);
    call.paren_token
        .surround(&mut tokens, |arguments| call.args.to_tokens(arguments));
    code_line(tokens)
}

/// Report every run of calls written in several places, and fail only where a file cannot be read.
pub fn run(arguments: &[String], report: &mut Vec<String>) -> ExitCode {
    let (finder, reading) = walk_program(arguments, |names| RunFinder {
        names,
        own: RepeatedCode::default(),
        texts: RepeatedCode::default(),
    });
    let mut accepted = AcceptedFindings::new(CHECK);
    finder
        .own
        .in_files(arguments)
        .report(&OWN_RUNS, &mut accepted, report);
    finder
        .texts
        .in_files(arguments)
        .report(&TEXT_RUNS, &mut accepted, report);
    accepted.report_unused(arguments, report);
    report_mode_exit_code(reading)
}
