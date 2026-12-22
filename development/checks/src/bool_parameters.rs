// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The check for parameters of type `bool`, where a two-value enum or a named field says what a yes or a no means
//! (.claude/core/CODE.md, "Shape and names").
//!
//! Run with no arguments, it reads every Rust file of `src/` that holds no tests; with files named, each of them. It
//! prints each such parameter of a function. A method that stores the value it is given is passed over, as are a
//! closure and the implementation of a trait the program does not define. It reports, and fails nothing.

use std::process::ExitCode;

use quote::ToTokens;
use syn::spanned::Spanned;
use syn::{Block, FnArg, PatType, Signature, Type};

use crate::accepted_findings::AcceptedFindings;
use crate::code_text::CodePlace;
use crate::program_walk::{
    is_asked_about, report_mode_exit_code, walk_program, CodeContext, CodeReader, ProgramNames,
};
use crate::rust_names;
use crate::touched_functions::STORING_METHODS;

/// The check's name in the table of accepted findings.
pub(crate) const CHECK: &str = "bool-parameters";
/// How the name of a method that stores one value starts.
const SETTER_START: &str = "set_";
/// What the report says of each parameter, and of how many there are.
const TAKES_A_BOOL: &str = "takes a bool: a two-value enum or a named field says what it means";
const PARAMETERS: &str = "bool parameters";

/// Each `bool` parameter of a function, by the function's name and its own.
struct ParameterFinder {
    names: ProgramNames,
    found: Vec<CodePlace>,
}

impl CodeReader for ParameterFinder {
    fn read_function(
        &mut self,
        context: &CodeContext<'_>,
        signature: &Signature,
        _body: Option<&Block>,
    ) {
        let implemented = context.implemented.as_ref();
        let is_foreign = implemented.is_some_and(|name| !self.names.has_trait(name));
        let function = signature.ident.to_string();
        if is_foreign || is_storing(&function) {
            return;
        }
        for parameter in signature.inputs.iter().filter_map(bool_parameter) {
            let name = format!("{function}({})", parameter.pat.to_token_stream());
            let span = parameter.span();
            self.found
                .push(CodePlace::new(context.path, (span, span), &name));
        }
    }
}

/// Whether a method's name says it stores the value it is given.
fn is_storing(function: &str) -> bool {
    function.starts_with(SETTER_START) || STORING_METHODS.contains(&function)
}

/// A function's argument, where its type is `bool`.
fn bool_parameter(argument: &FnArg) -> Option<&PatType> {
    let FnArg::Typed(parameter) = argument else {
        return None;
    };
    let is_bool =
        matches!(&*parameter.ty, Type::Path(path) if path.path.is_ident(rust_names::BOOL));
    is_bool.then_some(parameter)
}

/// Report every `bool` parameter, and fail only where a file cannot be read.
pub fn run(arguments: &[String], report: &mut Vec<String>) -> ExitCode {
    let (mut finder, reading) = walk_program(arguments, |names| ParameterFinder {
        names,
        found: Vec::new(),
    });
    let mut accepted = AcceptedFindings::new(CHECK);
    finder
        .found
        .retain(|place| is_asked_about(arguments, &place.path) && !accepted.accept(place));
    for place in &finder.found {
        let CodePlace { path, name, .. } = place;
        report.push(format!("{path}:{}: {TAKES_A_BOOL}: {name}", place.line()));
    }
    report.push(format!("{} {PARAMETERS}", finder.found.len()));
    accepted.report_unused(arguments, report);
    report_mode_exit_code(reading)
}
