// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The check for functions of the program written more than once: two or more whose parameters, result and body are the
//! same after their names are renamed one for one and their literals changed.
//!
//! Run with no arguments, it reads every Rust file of `src/` that holds no tests; with files named, each of them. It
//! prints each such function, those all of which implement a trait apart, since one mechanism of the trait replaces
//! them and not one shared function. A function under 40 tokens is passed over, and one that is a table, its whole body
//! a `match` with a plain value for each case. It reports, and fails nothing.

use std::collections::{BTreeMap, BTreeSet};
use std::process::ExitCode;

use proc_macro2::{Group, TokenStream, TokenTree};
use quote::ToTokens;
use syn::{Block, Expr, Signature, Stmt};

use crate::accepted_findings::AcceptedFindings;
use crate::code_text::{token_count, CodePlace, LIST_MARK};
use crate::named_values::is_plain;
use crate::program_walk::{report_mode_exit_code, walk_program, CodeContext, CodeReader};
use crate::repeated_code::{RepeatRule, RepeatedCode};
use crate::rust_names;

/// The check's name in the table of accepted findings.
pub(crate) const CHECK: &str = "duplicate-functions";
/// The fewest tokens of a function's parameters, result and body that make it worth writing once.
const FEWEST_TOKENS: usize = 40;
/// How many places make a finding, and what the report says of each.
const DUPLICATES: RepeatRule = RepeatRule {
    fewest_places: 2,
    said: "is a duplicate function",
};
const TRAIT_DUPLICATES: RepeatRule = RepeatRule {
    fewest_places: 2,
    said: "implements a trait as another type does",
};
/// What stands for a literal, and what starts the number that stands for a name.
const LITERAL_MARK: &str = "#";
const NAME_MARK: &str = "$";
/// What stands between the words of code as it is compared.
const WORD_SEPARATOR: &str = " ";
/// The mark that ends a type's own list of types.
const TYPES_END: char = '>';

/// Whether a function is a method of a trait's implementation.
#[derive(Clone, Copy, PartialEq, Eq)]
enum FunctionKind {
    TraitMethod,
    Own,
}

/// Every function long enough to be written once, by its code with its names numbered and its literals left out.
#[derive(Default)]
struct FunctionFinder {
    found: Vec<(String, FunctionKind, CodePlace)>,
}

impl CodeReader for FunctionFinder {
    fn read_function(
        &mut self,
        context: &CodeContext<'_>,
        signature: &Signature,
        body: Option<&Block>,
    ) {
        let Some(body) = body.filter(|body| !is_table(body)) else {
            return;
        };
        let parameters = signature.inputs.to_token_stream();
        let mut work = signature.output.to_token_stream();
        body.to_tokens(&mut work);
        if token_count(parameters.clone()) + token_count(work.clone()) < FEWEST_TOKENS {
            return;
        }
        let mut code = without_last_commas(parameters);
        code.extend(without_last_commas(work));
        let kind = match context.implemented {
            Some(_) => FunctionKind::TraitMethod,
            None => FunctionKind::Own,
        };
        let span = (signature.fn_token.span, body.brace_token.span.close());
        let name = signature.ident.to_string();
        self.found.push((
            comparable_code(code),
            kind,
            CodePlace::new(context.path, span, &name),
        ));
    }
}

impl FunctionFinder {
    /// The functions found, those whose every duplicate implements a trait apart from the rest.
    fn into_kinds(self) -> (RepeatedCode, RepeatedCode) {
        let own: BTreeSet<String> = self
            .found
            .iter()
            .filter(|(_, kind, _)| *kind == FunctionKind::Own)
            .map(|(code, ..)| code.clone())
            .collect();
        let (mut duplicates, mut of_traits) = (RepeatedCode::default(), RepeatedCode::default());
        for (code, _, place) in self.found {
            if own.contains(&code) {
                duplicates.add(code, place);
            } else {
                of_traits.add(code, place);
            }
        }
        (duplicates, of_traits)
    }
}

/// Whether a function is a table: its whole body one `match` that gives a plain value for each case.
fn is_table(body: &Block) -> bool {
    let [Stmt::Expr(Expr::Match(matched), None)] = body.stmts.as_slice() else {
        return false;
    };
    matched.arms.iter().all(|arm| is_plain(&arm.body))
}

/// Code without the comma that ends each list laid out one item a line, inside brackets or before a `>`, so that code
/// reads the same however it is laid out.
fn without_last_commas(code: TokenStream) -> TokenStream {
    let mut tokens = Vec::new();
    for token in code {
        let is_end = matches!(&token, TokenTree::Punct(mark) if mark.as_char() == TYPES_END);
        if is_end && tokens.last().is_some_and(is_comma) {
            tokens.pop();
        }
        tokens.push(match token {
            TokenTree::Group(group) => {
                let inside = without_last_commas(group.stream());
                TokenTree::Group(Group::new(group.delimiter(), inside))
            }
            other => other,
        });
    }
    if tokens.last().is_some_and(is_comma) {
        tokens.pop();
    }
    tokens.into_iter().collect()
}

fn is_comma(token: &TokenTree) -> bool {
    matches!(token, TokenTree::Punct(mark) if mark.as_char() == LIST_MARK)
}

/// Whether a name is one that code is compared by: a word of the language, or a case of its `Option` or `Result`.
fn is_fixed_word(name: &str) -> bool {
    rust_names::KEYWORDS.contains(&name) || [rust_names::OK, rust_names::ERR].contains(&name)
}

/// Code as it is compared: each literal one mark, and each name the number of its first appearance.
fn comparable_code(code: TokenStream) -> String {
    let mut words = Vec::new();
    push_words(code, &mut BTreeMap::new(), &mut words);
    words.join(WORD_SEPARATOR)
}

/// Add the words of some code as it is compared, the names already met by their numbers.
fn push_words(code: TokenStream, numbers: &mut BTreeMap<String, usize>, words: &mut Vec<String>) {
    for token in code {
        match token {
            TokenTree::Ident(name) => {
                let name = name.to_string();
                if is_fixed_word(&name) {
                    words.push(name);
                } else {
                    let next = numbers.len();
                    let number = *numbers.entry(name).or_insert(next);
                    words.push(format!("{NAME_MARK}{number}"));
                }
            }
            TokenTree::Literal(_) => words.push(LITERAL_MARK.to_string()),
            TokenTree::Punct(mark) => words.push(mark.as_char().to_string()),
            TokenTree::Group(group) => {
                let delimiter = format!("{:?}", group.delimiter());
                words.push(delimiter.clone());
                push_words(group.stream(), numbers, words);
                words.push(delimiter);
            }
        }
    }
}

/// Report every function written more than once, and fail only where a file cannot be read.
pub fn run(arguments: &[String], report: &mut Vec<String>) -> ExitCode {
    let (finder, reading) = walk_program(arguments, |_| FunctionFinder::default());
    let (duplicates, of_traits) = finder.into_kinds();
    let mut accepted = AcceptedFindings::new(CHECK);
    duplicates
        .in_files(arguments)
        .report(&DUPLICATES, &mut accepted, report);
    of_traits
        .in_files(arguments)
        .report(&TRAIT_DUPLICATES, &mut accepted, report);
    accepted.report_unused(arguments, report);
    report_mode_exit_code(reading)
}
