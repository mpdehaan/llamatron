// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The check that a function that can fail returns its crate's error type, never a text, and that no conversion of an
//! error is written by hand in three or more places (.claude/core/CODE.md, "The code").
//!
//! Run with no arguments, it reads every Rust file of `src/` that holds no tests; with files named, each of them. It
//! prints each function, method or alias whose result fails with a `String` or a `&str`, a window command's left out,
//! whose error the page reads as a text; and each place of a `map_err` whose argument is written the same in three or
//! more places. It fails where it prints any.

use std::collections::BTreeMap;
use std::process::ExitCode;

use quote::ToTokens;
use syn::spanned::Spanned;
use syn::visit::Visit;
use syn::{
    Attribute, ExprMethodCall, GenericArgument, ImplItemFn, Item, ItemFn, ItemType, PathArguments,
    ReturnType, TraitItemFn, Type,
};

use crate::{exit_code, is_test_only, program_files, read_trees, rust_names};

/// The texts a fallible result must not fail with.
const TEXTS: [&str; 2] = [rust_names::STRING, rust_names::STR];
/// How many places of one argument of a conversion by hand make a finding.
const REPEATED_PLACES: usize = 3;
/// What a report says of each finding.
const FAILS_WITH_A_TEXT: &str =
    "fails with a text: a function that can fail returns its crate's error type";
const CONVERTS_BY_HAND: &str =
    "converts an error by hand as two or more other places do, written once as a From instead, with";

/// The findings of one file, and the places of each `map_err` argument it writes.
struct ErrorFinder<'path> {
    path: &'path str,
    found: Vec<(usize, &'static str)>,
    conversions: &'path mut BTreeMap<String, Vec<(String, usize)>>,
}

impl ErrorFinder<'_> {
    /// Put a result among those found where it fails with a text.
    fn look_at_output(&mut self, output: &ReturnType) {
        if let ReturnType::Type(_, written) = output {
            if fails_with_a_text(written) {
                self.found
                    .push((written.span().start().line, FAILS_WITH_A_TEXT));
            }
        }
    }
}

impl<'tree> Visit<'tree> for ErrorFinder<'_> {
    fn visit_item(&mut self, item: &'tree Item) {
        if !is_test_only(item_attributes(item)) {
            syn::visit::visit_item(self, item);
        }
    }

    fn visit_item_fn(&mut self, function: &'tree ItemFn) {
        if !is_window_command(&function.attrs) {
            self.look_at_output(&function.sig.output);
        }
        syn::visit::visit_item_fn(self, function);
    }

    fn visit_impl_item_fn(&mut self, method: &'tree ImplItemFn) {
        if !is_test_only(&method.attrs) {
            self.look_at_output(&method.sig.output);
            syn::visit::visit_impl_item_fn(self, method);
        }
    }

    fn visit_trait_item_fn(&mut self, method: &'tree TraitItemFn) {
        self.look_at_output(&method.sig.output);
        syn::visit::visit_trait_item_fn(self, method);
    }

    fn visit_item_type(&mut self, alias: &'tree ItemType) {
        if fails_with_a_text(&alias.ty) {
            self.found
                .push((alias.ident.span().start().line, FAILS_WITH_A_TEXT));
        }
        syn::visit::visit_item_type(self, alias);
    }

    fn visit_expr_method_call(&mut self, call: &'tree ExprMethodCall) {
        if call.method == rust_names::MAP_ERR {
            let written = call.args.to_token_stream().to_string();
            let place = (self.path.to_string(), call.method.span().start().line);
            self.conversions.entry(written).or_default().push(place);
        }
        syn::visit::visit_expr_method_call(self, call);
    }
}

/// An item's attributes, where it is a kind that has them and can be compiled only for the tests.
fn item_attributes(item: &Item) -> &[Attribute] {
    match item {
        Item::Fn(function) => &function.attrs,
        Item::Impl(block) => &block.attrs,
        Item::Mod(module) => &module.attrs,
        Item::Const(constant) => &constant.attrs,
        Item::Static(value) => &value.attrs,
        Item::Trait(declared) => &declared.attrs,
        _ => &[],
    }
}

/// Whether a function is a window command, marked with an attribute whose last word is `command`.
fn is_window_command(attributes: &[Attribute]) -> bool {
    attributes.iter().any(|attribute| {
        attribute
            .path()
            .segments
            .last()
            .is_some_and(|word| word.ident == rust_names::COMMAND)
    })
}

/// Whether a type is a `Result` whose error is a `String` or a `&str`.
fn fails_with_a_text(written: &Type) -> bool {
    let Type::Path(path) = written else {
        return false;
    };
    let Some(last) = path.path.segments.last() else {
        return false;
    };
    let PathArguments::AngleBracketed(arguments) = &last.arguments else {
        return false;
    };
    last.ident == rust_names::RESULT
        && arguments
            .args
            .iter()
            .nth(1)
            .is_some_and(|error| matches!(error, GenericArgument::Type(error) if is_a_text(error)))
}

/// Whether a type is a `String`, or a `str` by reference.
fn is_a_text(written: &Type) -> bool {
    match written {
        Type::Reference(reference) => is_a_text(&reference.elem),
        Type::Path(path) => path
            .path
            .segments
            .last()
            .is_some_and(|word| TEXTS.iter().any(|text| word.ident == text)),
        _ => false,
    }
}

/// Report every function that fails with a text and every conversion of an error written the same in three or more
/// places, and fail where there is one or a file cannot be read.
pub fn run(arguments: &[String], report: &mut Vec<String>) -> ExitCode {
    let files = program_files(arguments);
    let (trees, reading) = read_trees(&files);
    let mut conversions: BTreeMap<String, Vec<(String, usize)>> = BTreeMap::new();
    for (path, tree) in &trees {
        let mut finder = ErrorFinder {
            path,
            found: Vec::new(),
            conversions: &mut conversions,
        };
        finder.visit_file(tree);
        report.extend(
            finder
                .found
                .iter()
                .map(|(line, said)| format!("{path}:{line}: {said}")),
        );
    }
    for (written, places) in conversions
        .iter()
        .filter(|(_, places)| places.len() >= REPEATED_PLACES)
    {
        report.extend(
            places
                .iter()
                .map(|(path, line)| format!("{path}:{line}: {CONVERTS_BY_HAND}: {written}")),
        );
    }
    exit_code(report, reading)
}
