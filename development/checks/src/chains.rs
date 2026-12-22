// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The chains of iterator steps in a file of Rust, read from its syntax tree: how many of a chain's steps do work, and
//! each `let` that holds a half-finished chain, for S5.

use syn::visit::{self, Visit};
use syn::{Expr, ExprMethodCall, Local};

use crate::rust_names;

/// The lines of each `let` that holds a half-finished chain.
#[derive(Default)]
pub struct FileChains {
    /// The line of each `let` whose value is a chain that has walked nothing yet.
    pub unfinished_lets: Vec<usize>,
}

impl<'ast> Visit<'ast> for FileChains {
    fn visit_local(&mut self, local: &'ast Local) {
        if holds_unfinished_chain(local) {
            self.unfinished_lets.push(local.let_token.span.start().line);
        }
        visit::visit_local(self, local);
    }
}

/// The chains of one block, such as a function's body.
pub(crate) fn block_chains(block: &syn::Block) -> FileChains {
    let mut found = FileChains::default();
    found.visit_block(block);
    found
}

/// How many calls of the chain that ends at a method call are given a closure: the steps of it that do work, whether
/// it walks a data structure or passes an option or a result along.
pub(crate) fn working_steps(last: &ExprMethodCall) -> usize {
    let calls = calls_in_order(last);
    calls.iter().filter(|call| takes_closure(call)).count()
}

/// Whether a method call is given a closure.
pub(crate) fn takes_closure(call: &ExprMethodCall) -> bool {
    let is_closure = |argument: &Expr| matches!(argument, Expr::Closure(_));
    call.args.iter().any(is_closure)
}

/// The method calls of a chain, from the first called to the last.
pub(crate) fn calls_in_order(last: &ExprMethodCall) -> Vec<&ExprMethodCall> {
    let mut calls = vec![last];
    let mut current = last;
    while let Expr::MethodCall(inner) = &*current.receiver {
        calls.push(inner);
        current = inner;
    }
    calls.reverse();
    calls
}

/// Whether a method call starts a walk over a data structure.
fn starts_walk(call: &ExprMethodCall) -> bool {
    rust_names::WALK_STARTS.contains(&call.method.to_string().as_str())
}

/// Whether a `let` holds a chain that has walked nothing yet: one of its calls starts a walk, and its value ends in a
/// step that only starts a walk or passes it on.
fn holds_unfinished_chain(local: &Local) -> bool {
    let Some(init) = &local.init else {
        return false;
    };
    let Expr::MethodCall(last) = &*init.expr else {
        return false;
    };
    let name = last.method.to_string();
    let is_walk = calls_in_order(last).iter().any(|call| starts_walk(call));
    is_walk && rust_names::PASSING_STEPS.contains(&name.as_str())
}
