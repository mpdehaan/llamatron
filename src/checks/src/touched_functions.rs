// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The check that every function a change touches is brought up whole (.claude/rules/STYLE.md, S2): each function holding
//! a line the working tree adds to the last commit, or every function of a file git does not track yet, is read from
//! the file's syntax tree and held to S4's and S8's numbers: at most four parameters, `self` among them; no bare `true`
//! or `false` passed to a call; and three blocks deep at most. A function exempted from one by an `#[expect]` of the
//! matching lint, with its reason, as a timing path's allowance is written (S3), is passed over for that one.
//!
//! Run with no arguments, it reads the change; with files named, every function of each, as its tests do. It prints
//! each function's breakages, one a line, as `path:line: function: what`, and fails where it prints any.
// Every item another module uses says what its name and signature cannot (.claude/rules/RUST.md).
#![warn(missing_docs)]

use std::collections::BTreeSet;
use std::process::ExitCode;

use llamatron_checks::added_lines;
use llamatron_names::words;
use proc_macro2::Span;
use syn::spanned::Spanned;
use syn::visit::{self, Visit};
use syn::{Attribute, Block, Expr, ExprLit, ImplItemFn, ItemFn, Lit, Signature};

/// The most parameters a function takes, `self` among them, and the most blocks deep its body goes.
const MOST_PARAMETERS: usize = 4;
const MOST_DEPTH: usize = 3;
/// The attribute that exempts; and a Rust file's suffix, built output and the checks' own samples, which break the rules
/// on purpose, never read in a change.
const RUST_SUFFIX: &str = ".rs";
const BUILT: &str = "/target/";
const SAMPLES: &str = "src/checks/tests/data/";
/// The methods that store the value they are given rather than choose what they do by it, and the types that hold a
/// value they are made with, by the start of their names.
const STORING_METHODS: [&str; 4] = [words::STORE, words::SWAP, words::SET, words::PUSH];
const VALUE_HOLDERS: [&str; 3] = ["Atomic", "Cell", "RefCell"];
/// What the check prints for each breakage.
const TOO_MANY_PARAMETERS: &str =
    "takes more than four parameters: one plain struct names them (S8)";
const BARE_YES_OR_NO: &str =
    "passes a bare true or false: a named let or a two-value enum says what it means (S8)";
const TOO_DEEP: &str =
    "goes more than three blocks deep: a turn of a loop or a block is a function of its own (S4)";
/// The exit codes: something reported, and a file that cannot be read.
const REPORTED: u8 = 1;
const FAILED: u8 = 2;

/// A function's breakages, by what it breaks.
struct Breakages {
    parameters: bool,
    bare: bool,
    depth: bool,
}

/// The blocks a function's body goes into, and the bare yes or no it passes, read from the body.
#[derive(Default)]
struct BodyReader {
    depth: usize,
    deepest: usize,
    bare: bool,
}

impl BodyReader {
    /// Read a block-bearing expression one block deeper.
    fn deeper(&mut self, read: impl FnOnce(&mut BodyReader)) {
        self.depth += 1;
        self.deepest = self.deepest.max(self.depth);
        read(self);
        self.depth -= 1;
    }

    /// Note a bare yes or no among a call's arguments.
    fn read_arguments<'a>(&mut self, arguments: impl Iterator<Item = &'a Expr>) {
        for argument in arguments {
            let is_bare = matches!(
                argument,
                Expr::Lit(ExprLit {
                    lit: Lit::Bool(_),
                    ..
                })
            );
            self.bare = self.bare || is_bare;
        }
    }
}

impl<'tree> Visit<'tree> for BodyReader {
    /// An `if` is a block deeper, its `else if` at its own depth.
    fn visit_expr_if(&mut self, branch: &'tree syn::ExprIf) {
        self.visit_expr(&branch.cond);
        self.deeper(|reader| reader.visit_block(&branch.then_branch));
        match branch.else_branch.as_ref().map(|(_, other)| other.as_ref()) {
            Some(Expr::If(next)) => self.visit_expr_if(next),
            Some(other) => self.deeper(|reader| reader.visit_expr(other)),
            None => {}
        }
    }

    fn visit_expr_match(&mut self, matched: &'tree syn::ExprMatch) {
        self.visit_expr(&matched.expr);
        self.deeper(|reader| matched.arms.iter().for_each(|arm| reader.visit_arm(arm)));
    }

    fn visit_expr_for_loop(&mut self, looped: &'tree syn::ExprForLoop) {
        self.visit_expr(&looped.expr);
        self.deeper(|reader| reader.visit_block(&looped.body));
    }

    fn visit_expr_while(&mut self, looped: &'tree syn::ExprWhile) {
        self.visit_expr(&looped.cond);
        self.deeper(|reader| reader.visit_block(&looped.body));
    }

    fn visit_expr_loop(&mut self, looped: &'tree syn::ExprLoop) {
        self.deeper(|reader| reader.visit_block(&looped.body));
    }

    /// A function's arguments, read for a bare yes or no, but for a variant's or a tuple struct's, which is a value.
    fn visit_expr_call(&mut self, call: &'tree syn::ExprCall) {
        if !is_constructor(&call.func) {
            self.read_arguments(call.args.iter());
        }
        visit::visit_expr_call(self, call);
    }

    /// A method's arguments, read as a function's are, but for a method that stores the value it is given.
    fn visit_expr_method_call(&mut self, call: &'tree syn::ExprMethodCall) {
        let method = call.method.to_string();
        if !STORING_METHODS.contains(&method.as_str()) {
            self.read_arguments(call.args.iter());
        }
        visit::visit_expr_method_call(self, call);
    }

    /// An item inside a body is read as a function of its own, if at all.
    fn visit_item(&mut self, _item: &'tree syn::Item) {}
}

/// Whether a call makes a value: of a variant or a tuple struct, named with a capital, such as `Some(true)`, or a holder
/// of a value made with it, such as `AtomicBool::new(false)`.
fn is_constructor(function: &Expr) -> bool {
    let Expr::Path(path) = function else {
        return false;
    };
    let names: Vec<String> = path
        .path
        .segments
        .iter()
        .map(|segment| segment.ident.to_string())
        .collect();
    let Some(last) = names.last() else {
        return false;
    };
    // The name before the last, which owns it, such as the AtomicBool of AtomicBool::new.
    let owner = names.iter().rev().nth(1);
    let holder =
        owner.is_some_and(|owner| VALUE_HOLDERS.iter().any(|start| owner.starts_with(start)));
    last.starts_with(char::is_uppercase) || (last == words::NEW && holder)
}

/// Whether a function's attributes expect a lint, exempting it from the rule the lint stands for.
fn expects(attributes: &[Attribute], lint: &str) -> bool {
    attributes
        .iter()
        .filter(|attribute| attribute.path().is_ident(words::EXPECT))
        .any(|attribute| names_lint(attribute, lint))
}

/// Whether an `#[expect]` names a lint among its lints, its reason read past.
fn names_lint(attribute: &Attribute, lint: &str) -> bool {
    let mut named = false;
    let read = attribute.parse_nested_meta(|meta| {
        let last = meta
            .path
            .segments
            .last()
            .map(|segment| segment.ident.to_string());
        named = named || last.is_some_and(|name| name == lint);
        if meta.input.peek(syn::Token![=]) {
            meta.value()?.parse::<Expr>()?;
        }
        Ok(())
    });
    read.is_ok() && named
}

/// What a function breaks, from its signature, its body and its attributes.
fn breakages(signature: &Signature, body: &Block, attributes: &[Attribute]) -> Breakages {
    let mut reader = BodyReader::default();
    reader.visit_block(body);
    Breakages {
        parameters: signature.inputs.len() > MOST_PARAMETERS
            && !expects(attributes, words::TOO_MANY_ARGUMENTS),
        bare: reader.bare && !expects(attributes, words::FN_PARAMS_EXCESSIVE_BOOLS),
        depth: reader.deepest > MOST_DEPTH && !expects(attributes, words::EXCESSIVE_NESTING),
    }
}

/// The functions of a file a change touches, each with what it breaks.
struct Finder<'l> {
    path: &'l str,
    touched: Option<&'l BTreeSet<usize>>,
    found: Vec<String>,
}

/// A function as the check reads it: its signature, its body, its attributes, and where it stands in its file.
struct Function<'f> {
    signature: &'f Signature,
    block: &'f Block,
    attributes: &'f [Attribute],
    span: Span,
}

impl Finder<'_> {
    /// Note a function's breakages, where the change touches it.
    fn note(&mut self, function: &Function<'_>) {
        let Function {
            signature,
            block,
            attributes,
            span,
        } = *function;
        let (first, last) = (span.start().line, span.end().line);
        let is_touched = self
            .touched
            .is_none_or(|lines| lines.range(first..=last).next().is_some());
        if !is_touched {
            return;
        }
        let broken = breakages(signature, block, attributes);
        let name = signature.ident.to_string();
        let what = [
            (broken.parameters, TOO_MANY_PARAMETERS),
            (broken.bare, BARE_YES_OR_NO),
            (broken.depth, TOO_DEEP),
        ];
        for (_, said) in what.iter().filter(|(breaks, _)| *breaks) {
            self.found
                .push(format!("{}:{first}: {name}: {said}", self.path));
        }
    }
}

impl<'tree> Visit<'tree> for Finder<'_> {
    fn visit_item_fn(&mut self, function: &'tree ItemFn) {
        self.note(&Function {
            signature: &function.sig,
            block: &function.block,
            attributes: &function.attrs,
            span: function.span(),
        });
        visit::visit_item_fn(self, function);
    }

    fn visit_impl_item_fn(&mut self, function: &'tree ImplItemFn) {
        self.note(&Function {
            signature: &function.sig,
            block: &function.block,
            attributes: &function.attrs,
            span: function.span(),
        });
        visit::visit_impl_item_fn(self, function);
    }
}

/// Every breakage of the functions a change touches in a file, or why the file cannot be read.
fn file_breakages(path: &str, touched: Option<&BTreeSet<usize>>) -> Result<Vec<String>, String> {
    let text = std::fs::read_to_string(path).map_err(|problem| format!("{path}: {problem}"))?;
    let tree = syn::parse_file(&text).map_err(|problem| format!("{path}: {problem}"))?;
    let mut finder = Finder {
        path,
        touched,
        found: Vec::new(),
    };
    finder.visit_file(&tree);
    Ok(finder.found)
}

fn main() -> ExitCode {
    let named: Vec<String> = std::env::args().skip(1).collect();
    let chosen = if named.is_empty() {
        let mut changed = added_lines();
        changed.retain(|path, _| !path.starts_with(SAMPLES));
        changed
    } else {
        named.into_iter().map(|file| (file, None)).collect()
    };
    let (mut reported, mut unreadable) = (false, false);
    for (path, touched) in &chosen {
        if !path.ends_with(RUST_SUFFIX) || path.contains(BUILT) {
            continue;
        }
        match file_breakages(path, touched.as_ref()) {
            Ok(found) => {
                reported = reported || !found.is_empty();
                for line in &found {
                    println!("{line}");
                }
            }
            Err(problem) => {
                eprintln!("{problem}");
                unreadable = true;
            }
        }
    }
    if unreadable {
        return ExitCode::from(FAILED);
    }
    if reported {
        return ExitCode::from(REPORTED);
    }
    ExitCode::SUCCESS
}
