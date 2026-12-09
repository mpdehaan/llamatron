// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The check of public items that nothing uses (CLAUDE.md, S14). The compiler warns of an unused item
//! only while the item is private to its crate; a `pub` constant, function or type that no crate names passes it
//! silently. This check reads every Rust file of `src/` and `development/`, gathers each `pub` item (a constant, a
//! static, a function, a type, a trait, and an inherent impl's constant or function), and counts each name's every
//! appearance, inside macros and inline format arguments included.
//!
//! A name that appears no more often than it is defined is reported. A name defined twice and used once is not, so
//! the check can miss an unused item whose name another item shares, and never reports a used one. With files named,
//! it reads only those, as its test does.
//!
//! Only the program's own code and the development tools keep a program's item in use: a name in a file of tests, or in
//! a `#[cfg(test)]` module of a program's file, does not, since what only tests use is obsolete (BLD4). An item of a
//! file of tests, a helper of the tests, is kept in use by the tests, and so is an item of a crate the tests share
//! with the development tools, such as the screen reader.

use std::collections::BTreeMap;
use std::process::ExitCode;

use proc_macro2::{TokenStream, TokenTree};
use quote::ToTokens;
use syn::visit::Visit;
use syn::{ImplItem, ItemImpl, Visibility};

use crate::{
    every_rust_file, is_test_file, is_test_only, rust_names, FAILED, REPORTED, RUST_SUFFIX,
    SAMPLES, UNPARSED, UNREADABLE,
};

/// What a report says of an item that nothing names.
const NAMED_NOWHERE: &str = "is named nowhere else: remove it";
/// The marks around an inline format argument's name, as in `"{name}"` or `"{name:>4}"`.
const ARGUMENT_OPEN: char = '{';
const ARGUMENT_ENDS: [char; 2] = ['}', ':'];

/// A public item's name and the line it is defined on.
struct Definition {
    name: String,
    line: usize,
}

/// The public items one file defines.
#[derive(Default)]
struct Definitions {
    found: Vec<Definition>,
}

impl Definitions {
    /// Add an item where it is public and is not a program's entry point.
    fn add(&mut self, visibility: &Visibility, name: &syn::Ident) {
        let is_entry = name == rust_names::MAIN;
        if matches!(visibility, Visibility::Public(_)) && !is_entry {
            self.found.push(Definition {
                name: name.to_string(),
                line: name.span().start().line,
            });
        }
    }
}

impl<'tree> Visit<'tree> for Definitions {
    fn visit_item_const(&mut self, item: &'tree syn::ItemConst) {
        self.add(&item.vis, &item.ident);
    }

    fn visit_item_static(&mut self, item: &'tree syn::ItemStatic) {
        self.add(&item.vis, &item.ident);
    }

    fn visit_item_fn(&mut self, item: &'tree syn::ItemFn) {
        self.add(&item.vis, &item.sig.ident);
    }

    fn visit_item_struct(&mut self, item: &'tree syn::ItemStruct) {
        self.add(&item.vis, &item.ident);
    }

    fn visit_item_enum(&mut self, item: &'tree syn::ItemEnum) {
        self.add(&item.vis, &item.ident);
    }

    fn visit_item_type(&mut self, item: &'tree syn::ItemType) {
        self.add(&item.vis, &item.ident);
    }

    fn visit_item_trait(&mut self, item: &'tree syn::ItemTrait) {
        self.add(&item.vis, &item.ident);
    }

    fn visit_item_impl(&mut self, item: &'tree ItemImpl) {
        if item.trait_.is_some() {
            return;
        }
        for inner in &item.items {
            match inner {
                ImplItem::Const(constant) => self.add(&constant.vis, &constant.ident),
                ImplItem::Fn(function) => self.add(&function.vis, &function.sig.ident),
                _ => {}
            }
        }
    }
}

/// Count each inline format argument's name in a string literal, such as `name` in `"{name:>4}"`.
fn count_arguments(literal: &str, counts: &mut BTreeMap<String, usize>) {
    for (at, _) in literal.match_indices(ARGUMENT_OPEN) {
        let rest = &literal[at + ARGUMENT_OPEN.len_utf8()..];
        let length = rest
            .find(|character: char| !(character.is_alphanumeric() || character == '_'))
            .unwrap_or(rest.len());
        let closes = rest[length..].starts_with(ARGUMENT_ENDS);
        if length > 0 && closes {
            *counts.entry(rest[..length].to_string()).or_default() += 1;
        }
    }
}

/// Count every name in a stream of tokens, its groups' tokens and its string literals' format arguments included.
fn count_names(tokens: TokenStream, counts: &mut BTreeMap<String, usize>) {
    for token in tokens {
        match token {
            TokenTree::Ident(name) => *counts.entry(name.to_string()).or_default() += 1,
            TokenTree::Group(group) => count_names(group.stream(), counts),
            TokenTree::Literal(literal) => count_arguments(&literal.to_string(), counts),
            TokenTree::Punct(_) => {}
        }
    }
}

/// The counts of each name: in every file, and in the program's own code alone.
#[derive(Default)]
struct NameCounts {
    everywhere: BTreeMap<String, usize>,
    in_program: BTreeMap<String, usize>,
}

impl NameCounts {
    /// How often an item's name appears where it keeps the item in use: anywhere for a helper of the tests, in the
    /// program's own code for any other item.
    fn uses_of(&self, path: &str, name: &str) -> usize {
        let counts = if is_test_file(path) || is_shared_test_helper(path) {
            &self.everywhere
        } else {
            &self.in_program
        };
        counts.get(name).copied().unwrap_or(0)
    }
}

/// The crates the tests share with the development tools, such as the screen reader: the tests' own code, whose items
/// the tests' use keeps in use (CLAUDE.md, BLD4), although they are not files of tests.
const SHARED_TEST_HELPERS: [&str; 1] = ["/screen_reader/"];

/// Whether a file belongs to a crate the tests share with the development tools.
fn is_shared_test_helper(path: &str) -> bool {
    SHARED_TEST_HELPERS
        .iter()
        .any(|folder| path.contains(folder))
}

/// What one file adds: its public items, and the count of each name it holds.
fn read_file(path: &str, counts: &mut NameCounts) -> Result<Vec<Definition>, String> {
    let text = std::fs::read_to_string(path).map_err(|_| format!("{path}: {UNREADABLE}"))?;
    let tree =
        syn::parse_file(&text).map_err(|problem| format!("{path}: {UNPARSED}: {problem}"))?;
    let tokens: TokenStream = text
        .parse()
        .map_err(|problem| format!("{path}: {UNPARSED}: {problem}"))?;
    count_names(tokens, &mut counts.everywhere);
    if !is_test_file(path) {
        count_program_names(&tree, &mut counts.in_program);
    }
    let mut definitions = Definitions::default();
    definitions.visit_file(&tree);
    Ok(definitions.found)
}

/// Count the names of a program's file, its `#[cfg(test)]` modules left out.
fn count_program_names(tree: &syn::File, counts: &mut BTreeMap<String, usize>) {
    for item in &tree.items {
        let is_tests = matches!(item, syn::Item::Mod(module) if is_test_only(&module.attrs));
        if !is_tests {
            count_names(item.to_token_stream(), counts);
        }
    }
}

/// Report every public item that nothing names, and fail where there is one or a file cannot be read.
pub fn run(arguments: &[String], report: &mut Vec<String>) -> ExitCode {
    let mut counts = NameCounts::default();
    let mut defined: Vec<(String, Definition)> = Vec::new();
    let mut unreadable = false;
    let named: Vec<String> = arguments.to_vec();
    let files = if named.is_empty() {
        every_rust_file()
            .into_iter()
            .filter(|path| !path.starts_with(SAMPLES))
            .collect()
    } else {
        named
    };
    let read = files.iter().filter(|path| path.ends_with(RUST_SUFFIX));
    for path in read {
        match read_file(path, &mut counts) {
            Ok(found) => defined.extend(found.into_iter().map(|item| (path.clone(), item))),
            Err(problem) => {
                eprintln!("{problem}");
                unreadable = true;
            }
        }
    }
    let mut definitions_of: BTreeMap<&str, usize> = BTreeMap::new();
    for (_, item) in &defined {
        *definitions_of.entry(item.name.as_str()).or_default() += 1;
    }
    let mut reported = false;
    for (path, item) in &defined {
        let uses = counts.uses_of(path, &item.name);
        if uses <= definitions_of[item.name.as_str()] {
            report.push(format!(
                "{path}:{}: {} {NAMED_NOWHERE}",
                item.line, item.name
            ));
            reported = true;
        }
    }
    if unreadable {
        ExitCode::from(FAILED)
    } else if reported {
        ExitCode::from(REPORTED)
    } else {
        ExitCode::SUCCESS
    }
}
