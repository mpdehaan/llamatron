// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The check that every function a change touches is brought up whole (.claude/core/CODE.md, "The code"): each function
//! the working tree adds a line to or takes one from since the last commit, a change that only renames aside, or every function of a
//! file git does not track yet, is read from the file's syntax tree and held to what the shape rules can be counted
//! by: at most four parameters, `self` among them, but in an implementation of a trait, which gives them; no `true`
//! or `false` passed to a call bare or labelled by a `let`;
//! three blocks deep at most; at most three steps of one chain given a closure; and no `let` holding a half-finished
//! chain. A function exempted from one by an `#[expect]` of the matching lint, with its reason, as a timing path's
//! allowance is written, is passed over for that one.
//!
//! Run with no arguments, it reads the change; with files named, every function of each, as its tests do. It prints
//! each function's breakages, one a line, as `path:line: function: what`, and fails where it prints any.

use std::collections::BTreeSet;
use std::process::ExitCode;

use proc_macro2::Span;
use syn::spanned::Spanned;
use syn::visit::{self, Visit};
use syn::{Attribute, Block, Expr, ExprLit, ImplItemFn, ItemFn, ItemImpl, Lit, Signature};

use crate::chains::{block_chains, working_steps};
use crate::changed_lines::{touched_lines, ChangedFiles, ChangedLines};
use crate::{rust_names, BUILT, FAILED, REPORTED, RUST_SUFFIX, SAMPLES};

/// The most parameters a function takes, `self` among them, and the most blocks deep its body goes.
const MOST_PARAMETERS: usize = 4;
const MOST_DEPTH: usize = 3;
/// The methods that store the value they are given rather than choose what they do by it, and the types that hold a
/// value they are made with, by the start of their names.
pub(crate) const STORING_METHODS: [&str; 9] = [
    rust_names::STORE,
    rust_names::SWAP,
    rust_names::SET,
    rust_names::PUSH,
    rust_names::APPEND,
    rust_names::CREATE,
    rust_names::CREATE_NEW,
    rust_names::READ,
    rust_names::WRITE,
];
const VALUE_HOLDERS: [&str; 3] = ["Atomic", "Cell", "RefCell"];
/// What the check prints for each breakage.
const TOO_MANY_PARAMETERS: &str =
    "takes more than four parameters: the values of the thing are one type, and what is done to it another";
const BARE_YES_OR_NO: &str =
    "passes a bare true or false: a two-value enum or a named field says what it means";
const LABELLED_YES_OR_NO: &str =
    "labels a true or false with a let: a two-value enum or a named field says what it means";
const TOO_DEEP: &str =
    "goes more than three blocks deep: a turn of a loop or a block is a function of its own";
const TOO_MANY_WORKING_STEPS: &str =
    "chains more than three steps that take a closure: a function named for what it gets holds them";
const UNFINISHED_LET: &str = "holds a half-finished chain in a let: a let names a result";
/// The most steps of one chain that take a closure.
const MOST_WORKING_STEPS: usize = 3;

/// The blocks a function's body goes into, the yes or no it passes bare or labelled by a `let`, and its longest
/// chain's working steps, read from the body.
#[derive(Default)]
struct BodyReader {
    depth: usize,
    deepest: usize,
    bare: bool,
    /// The names of the `let`s whose whole value is a true or a false, and whether one is passed to a call.
    labels: BTreeSet<String>,
    labelled: bool,
    most_working_steps: usize,
}

impl BodyReader {
    /// Read a block-bearing expression one block deeper.
    fn deeper(&mut self, read: impl FnOnce(&mut BodyReader)) {
        self.depth += 1;
        self.deepest = self.deepest.max(self.depth);
        read(self);
        self.depth -= 1;
    }

    /// Note a bare yes or no among a call's arguments, and one a `let` only labels.
    fn read_arguments<'a>(&mut self, arguments: impl Iterator<Item = &'a Expr>) {
        for argument in arguments {
            self.bare = self.bare || is_yes_or_no(argument);
            let label = plain_name(argument);
            let is_label = label.is_some_and(|name| self.labels.contains(&name));
            self.labelled = self.labelled || is_label;
        }
    }
}

/// Whether an expression is a true or a false typed in place.
fn is_yes_or_no(expression: &Expr) -> bool {
    matches!(
        expression,
        Expr::Lit(ExprLit {
            lit: Lit::Bool(_),
            ..
        })
    )
}

/// The name an expression is, where it is one name alone.
fn plain_name(expression: &Expr) -> Option<String> {
    let Expr::Path(path) = expression else {
        return None;
    };
    path.path.get_ident().map(ToString::to_string)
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
        self.most_working_steps = self.most_working_steps.max(working_steps(call));
        visit::visit_expr_method_call(self, call);
    }

    /// A `let` whose whole value is a true or a false gives it a name, which is a label where it is passed to a call.
    fn visit_local(&mut self, local: &'tree syn::Local) {
        let value = local.init.as_ref().map(|init| init.expr.as_ref());
        if let (Some(value), syn::Pat::Ident(name)) = (value, &local.pat) {
            if is_yes_or_no(value) {
                self.labels.insert(name.ident.to_string());
            }
        }
        visit::visit_local(self, local);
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
    last.starts_with(char::is_uppercase) || (last == rust_names::NEW && holder)
}

/// Whether a function's attributes expect a lint, exempting it from the rule the lint stands for.
fn expects(attributes: &[Attribute], lint: &str) -> bool {
    attributes
        .iter()
        .filter(|attribute| attribute.path().is_ident(rust_names::EXPECT))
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
fn breakages(signature: &Signature, body: &Block, attributes: &[Attribute]) -> Vec<&'static str> {
    let mut reader = BodyReader::default();
    reader.visit_block(body);
    let chains = block_chains(body);
    let too_many = signature.inputs.len() > MOST_PARAMETERS;
    let allows_many = expects(attributes, rust_names::TOO_MANY_ARGUMENTS);
    let allows_flags = expects(attributes, rust_names::FN_PARAMS_EXCESSIVE_BOOLS);
    let allows_depth = expects(attributes, rust_names::EXCESSIVE_NESTING);
    let rules = [
        (too_many && !allows_many, TOO_MANY_PARAMETERS),
        (reader.bare && !allows_flags, BARE_YES_OR_NO),
        (reader.labelled && !allows_flags, LABELLED_YES_OR_NO),
        (reader.deepest > MOST_DEPTH && !allows_depth, TOO_DEEP),
        (
            reader.most_working_steps > MOST_WORKING_STEPS,
            TOO_MANY_WORKING_STEPS,
        ),
        (!chains.unfinished_lets.is_empty(), UNFINISHED_LET),
    ];
    let said_of_broken = |(breaks, said): &(bool, &'static str)| breaks.then_some(*said);
    rules.iter().filter_map(said_of_broken).collect()
}

/// The functions of a file a change touches, each with what it breaks.
struct TouchedFunctionFinder<'l> {
    path: &'l str,
    touched: Option<&'l ChangedLines>,
    found: Vec<String>,
    /// Whether the functions read now implement a trait, whose parameters the trait gives them.
    is_in_trait_impl: bool,
}

/// A function as the check reads it: its signature, its body, its attributes, and where it stands in its file.
struct Function<'f> {
    signature: &'f Signature,
    block: &'f Block,
    attributes: &'f [Attribute],
    span: Span,
}

impl TouchedFunctionFinder<'_> {
    /// Note a function's breakages, where the change touches it.
    fn note(&mut self, function: &Function<'_>) {
        let Function {
            signature,
            block,
            attributes,
            span,
        } = *function;
        let (first, last) = (span.start().line, span.end().line);
        let is_touched = self.touched.is_none_or(|lines| lines.touches(first, last));
        if !is_touched {
            return;
        }
        let name = signature.ident.to_string();
        let is_own_signature = |said: &&str| !self.is_in_trait_impl || *said != TOO_MANY_PARAMETERS;
        let broken: Vec<&str> = breakages(signature, block, attributes)
            .into_iter()
            .filter(is_own_signature)
            .collect();
        for said in broken {
            self.found
                .push(format!("{}:{first}: {name}: {said}", self.path));
        }
    }
}

impl<'tree> Visit<'tree> for TouchedFunctionFinder<'_> {
    fn visit_item_fn(&mut self, function: &'tree ItemFn) {
        self.note(&Function {
            signature: &function.sig,
            block: &function.block,
            attributes: &function.attrs,
            span: function.span(),
        });
        visit::visit_item_fn(self, function);
    }

    /// The functions of an implementation, read knowing whether it implements a trait.
    fn visit_item_impl(&mut self, implemented: &'tree ItemImpl) {
        let was_in_trait_impl = self.is_in_trait_impl;
        self.is_in_trait_impl = implemented.trait_.is_some();
        visit::visit_item_impl(self, implemented);
        self.is_in_trait_impl = was_in_trait_impl;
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
fn file_breakages(path: &str, touched: Option<&ChangedLines>) -> Result<Vec<String>, String> {
    let text = std::fs::read_to_string(path).map_err(|problem| format!("{path}: {problem}"))?;
    let tree = syn::parse_file(&text).map_err(|problem| format!("{path}: {problem}"))?;
    let mut finder = TouchedFunctionFinder {
        path,
        touched,
        found: Vec::new(),
        is_in_trait_impl: false,
    };
    finder.visit_file(&tree);
    Ok(finder.found)
}

pub fn run(arguments: &[String], report: &mut Vec<String>) -> ExitCode {
    let named: Vec<String> = arguments.to_vec();
    let chosen: Result<ChangedFiles, String> = if named.is_empty() {
        touched_lines().map(|mut changed| {
            changed.retain(|path, _| !path.starts_with(SAMPLES));
            changed
        })
    } else {
        Ok(named.into_iter().map(|file| (file, None)).collect())
    };
    let chosen = match chosen {
        Ok(chosen) => chosen,
        Err(problem) => {
            eprintln!("{problem}");
            return ExitCode::from(FAILED);
        }
    };
    let (mut reported, mut unreadable) = (false, false);
    for (path, touched) in &chosen {
        if !path.ends_with(RUST_SUFFIX) || path.contains(BUILT) {
            continue;
        }
        match file_breakages(path, touched.as_ref()) {
            Ok(found) => {
                reported = reported || !found.is_empty();
                report.extend(found.iter().cloned());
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
