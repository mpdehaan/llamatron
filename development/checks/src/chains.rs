// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The chains of iterator steps in a file of Rust, read from its syntax tree: what each chain starts from, the steps
//! it takes, and the shape of each closure it is given. The audit of chains lists them by what they ask, so that a
//! question asked of one data structure in many places is seen and given a function (.claude/rules/STYLE.md, S6); a
//! `let` that holds a half-finished chain is found for S5.

use proc_macro2::{Delimiter, Group, Ident, TokenStream, TokenTree};
use quote::ToTokens;
use syn::visit::{self, Visit};
use syn::{Expr, ExprMethodCall, Local, Member};

use crate::rename_only::NAME_MARK;
use crate::rust_names::{self, KEYWORDS};

/// What joins a chain's step names where they are shown.
const STEP_JOINER: &str = " . ";

/// One step of a chain: the method called, and the shape of the closure it is given, where it is given one.
pub struct Step {
    /// The method's name.
    pub name: String,
    /// The closure's shape: its tokens with every local name replaced by one mark.
    pub closure: Option<String>,
}

/// One chain of iterator steps: the name it starts from, its steps from the one that starts the walk, and its line.
pub struct Chain {
    /// The last name of the expression the walk starts on: a table, a field, a variable or a method.
    pub start: String,
    /// The steps, from the one that starts the walk.
    pub steps: Vec<Step>,
    /// The line the chain's last step is called on.
    pub line: usize,
}

impl Chain {
    /// The chain's step names in order, joined.
    pub fn step_names(&self) -> String {
        let names: Vec<&str> = self.steps.iter().map(|step| step.name.as_str()).collect();
        names.join(STEP_JOINER)
    }

    /// The question the chain asks: its first step that searches or tests, with its closure's shape.
    pub fn question(&self) -> Option<String> {
        let asking = self
            .steps
            .iter()
            .find(|step| rust_names::ASKING_STEPS.contains(&step.name.as_str()))?;
        let closure = asking.closure.as_deref()?;
        Some(format!("{}({closure})", asking.name))
    }

    /// How many of the chain's steps take a closure, which are the steps that do work.
    pub fn working_step_count(&self) -> usize {
        let takes_closure = |step: &&Step| step.closure.is_some();
        self.steps.iter().filter(takes_closure).count()
    }
}

/// What a file's chains are, and the lines of each `let` that holds a half-finished chain.
#[derive(Default)]
pub struct FileChains {
    /// Every chain of the file, in the order it is met.
    pub chains: Vec<Chain>,
    /// The line of each `let` whose value is a chain that has walked nothing yet.
    pub unfinished_lets: Vec<usize>,
}

impl<'ast> Visit<'ast> for FileChains {
    fn visit_expr_method_call(&mut self, call: &'ast ExprMethodCall) {
        self.chains.extend(read_chain(call));
        let mut current = call;
        loop {
            for argument in &current.args {
                self.visit_expr(argument);
            }
            let Expr::MethodCall(inner) = &*current.receiver else {
                self.visit_expr(&current.receiver);
                return;
            };
            current = inner;
        }
    }

    fn visit_local(&mut self, local: &'ast Local) {
        if holds_unfinished_chain(local) {
            self.unfinished_lets.push(local.let_token.span.start().line);
        }
        visit::visit_local(self, local);
    }
}

/// The chains of a parsed file.
pub fn chains_of(file: &syn::File) -> FileChains {
    let mut found = FileChains::default();
    found.visit_file(file);
    found
}

/// The chains of one block, such as a function's body.
pub fn block_chains(block: &syn::Block) -> FileChains {
    let mut found = FileChains::default();
    found.visit_block(block);
    found
}

/// How many calls of the chain that ends at a method call are given a closure: the steps of it that do work, whether
/// it walks a data structure or passes an option or a result along.
pub fn working_steps(last: &ExprMethodCall) -> usize {
    let calls = calls_in_order(last);
    calls.iter().filter(|call| takes_closure(call)).count()
}

/// Whether a method call is given a closure.
fn takes_closure(call: &ExprMethodCall) -> bool {
    let is_closure = |argument: &Expr| matches!(argument, Expr::Closure(_));
    call.args.iter().any(is_closure)
}

/// The method calls of a chain, from the first called to the last.
fn calls_in_order(last: &ExprMethodCall) -> Vec<&ExprMethodCall> {
    let mut calls = vec![last];
    let mut current = last;
    while let Expr::MethodCall(inner) = &*current.receiver {
        calls.push(inner);
        current = inner;
    }
    calls.reverse();
    calls
}

/// The chain that ends at a method call, where one of its calls starts a walk.
fn read_chain(last: &ExprMethodCall) -> Option<Chain> {
    let calls = calls_in_order(last);
    let first = calls.iter().position(|call| starts_walk(call))?;
    let walking = calls.get(first..)?;
    let starter = walking.first()?;
    Some(Chain {
        start: last_name(&starter.receiver),
        steps: walking.iter().map(|call| read_step(call)).collect(),
        line: last.method.span().start().line,
    })
}

/// Whether a method call starts a walk over a data structure.
fn starts_walk(call: &ExprMethodCall) -> bool {
    rust_names::WALK_STARTS.contains(&call.method.to_string().as_str())
}

/// One call of a chain as a step.
fn read_step(call: &ExprMethodCall) -> Step {
    let closure = call.args.iter().find_map(|argument| match argument {
        Expr::Closure(closure) => Some(shape_of(closure.to_token_stream())),
        _ => None,
    });
    Step {
        name: call.method.to_string(),
        closure,
    }
}

/// The last name of an expression: a path's last segment, a field's name or a method's, looking through a reference
/// and parentheses; empty for any other expression.
fn last_name(expression: &Expr) -> String {
    match expression {
        Expr::Path(path) => path
            .path
            .segments
            .last()
            .map(|segment| segment.ident.to_string()),
        Expr::Field(field) => match &field.member {
            Member::Named(name) => Some(name.to_string()),
            Member::Unnamed(_) => None,
        },
        Expr::MethodCall(call) => Some(call.method.to_string()),
        Expr::Reference(reference) => Some(last_name(&reference.expr)),
        Expr::Paren(inner) => Some(last_name(&inner.expr)),
        _ => None,
    }
    .unwrap_or_default()
}

/// Whether a `let` holds a chain that has walked nothing yet: its value ends in a step that only starts a walk or
/// passes it on.
fn holds_unfinished_chain(local: &Local) -> bool {
    let Some(init) = &local.init else {
        return false;
    };
    let Expr::MethodCall(last) = &*init.expr else {
        return false;
    };
    let name = last.method.to_string();
    read_chain(last).is_some() && rust_names::PASSING_STEPS.contains(&name.as_str())
}

/// The shape of some tokens: every local name replaced by one mark, with keywords, types and the names of called
/// methods as written.
fn shape_of(tokens: TokenStream) -> String {
    shaped(tokens).to_string()
}

/// Tokens with every local name replaced by the mark of a name.
fn shaped(tokens: TokenStream) -> TokenStream {
    let mut out = TokenStream::new();
    let mut rest = tokens.into_iter().peekable();
    while let Some(tree) = rest.next() {
        let is_called = matches!(
            rest.peek(),
            Some(TokenTree::Group(group)) if group.delimiter() == Delimiter::Parenthesis
        );
        out.extend([shaped_tree(tree, is_called)]);
    }
    out
}

/// One token as a shape holds it; a name that is called is a method's, and stays.
fn shaped_tree(tree: TokenTree, is_called: bool) -> TokenTree {
    match tree {
        TokenTree::Group(group) => {
            TokenTree::Group(Group::new(group.delimiter(), shaped(group.stream())))
        }
        TokenTree::Ident(name) if !is_called && is_local_name(&name) => {
            TokenTree::Ident(Ident::new(NAME_MARK, name.span()))
        }
        other => other,
    }
}

/// Whether a name is a local one: no keyword, and no type or variant, which start with a capital.
fn is_local_name(name: &Ident) -> bool {
    let text = name.to_string();
    let starts_capital = text.chars().next().is_some_and(char::is_uppercase);
    !starts_capital && !KEYWORDS.contains(&text.as_str())
}
