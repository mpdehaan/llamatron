// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The check of the forms of Rust the code never writes: a macro of its own, a function named as a getter with `get_`,
//! and `unsafe` outside the files that call the system, the sampler or a hosted plugin (.claude/core/CODE.md, "The
//! code").
//!
//! Run with no arguments, it reads every Rust file of `src/` and `development/`, tests included; with files named, each
//! of them. It prints each place that writes such a form, and fails where it prints any.

use std::process::ExitCode;

use proc_macro2::Span;
use syn::visit::Visit;
use syn::{ExprUnsafe, ItemImpl, ItemMacro, ItemTrait, Macro, Signature, StmtMacro, TypeBareFn};

use crate::{every_rust_file, exit_code, read_trees, rust_names, BUILT, RUST_SUFFIX, SAMPLES};

/// The files that call the operating system's, the sampler's or a hosted plugin's functions, and the memory shared
/// with a plugin's process, the only ones that write `unsafe` (3986 A).
const CALLS_THE_SYSTEM: [&str; 11] = [
    "src/backend/src/audio/clock.rs",
    "src/backend/src/engine/workers.rs",
    "src/backend/src/fluid/mod.rs",
    "src/ux/tauri/src/platform.rs",
    "src/plugin_host/src/hosting/module.rs",
    "src/plugin_host/src/hosting/plugin.rs",
    "src/plugin_host/src/hosting/host_interfaces.rs",
    "src/plugin_host/src/hosting/processing.rs",
    "src/plugin_host/src/hosting/window.rs",
    "src/plugin_host/src/shared_block.rs",
    "src/tests/test_plugins/src/plugin.rs",
];
/// How a getter's name would start.
const GETTER_START: &str = "get_";
/// What a report says of each form.
const DEFINES_A_MACRO: &str = "defines a macro: the code adds no macro of its own";
const NAMES_A_GETTER: &str = "names a function get_: a getter is a bare noun";
const WRITES_UNSAFE: &str =
    "writes unsafe outside the files that call the operating system, the sampler or a hosted plugin";

/// The places of a file that write a form the code never writes, each by its line and what a report says of it.
struct FormFinder {
    may_write_unsafe: bool,
    found: Vec<(usize, &'static str)>,
}

impl FormFinder {
    /// Put a place among those found.
    fn find(&mut self, span: Span, said: &'static str) {
        self.found.push((span.start().line, said));
    }

    /// Put a place that writes `unsafe` among those found, where the file may not.
    fn find_unsafe(&mut self, unsafety: Option<&syn::token::Unsafe>) {
        if let Some(unsafety) = unsafety {
            if !self.may_write_unsafe {
                self.find(unsafety.span, WRITES_UNSAFE);
            }
        }
    }

    /// Put a macro's call among those found where it defines a macro.
    fn look_at_macro(&mut self, called: &Macro) {
        if let Some(name) = called
            .path
            .get_ident()
            .filter(|name| *name == rust_names::MACRO_RULES)
        {
            self.find(name.span(), DEFINES_A_MACRO);
        }
    }
}

impl<'tree> Visit<'tree> for FormFinder {
    fn visit_item_macro(&mut self, item: &'tree ItemMacro) {
        self.look_at_macro(&item.mac);
        syn::visit::visit_item_macro(self, item);
    }

    fn visit_stmt_macro(&mut self, statement: &'tree StmtMacro) {
        self.look_at_macro(&statement.mac);
        syn::visit::visit_stmt_macro(self, statement);
    }

    /// Every function's signature, an item's, a method's and a trait's alike.
    fn visit_signature(&mut self, signature: &'tree Signature) {
        if signature.ident.to_string().starts_with(GETTER_START) {
            self.find(signature.ident.span(), NAMES_A_GETTER);
        }
        self.find_unsafe(signature.unsafety.as_ref());
        syn::visit::visit_signature(self, signature);
    }

    fn visit_expr_unsafe(&mut self, block: &'tree ExprUnsafe) {
        self.find_unsafe(Some(&block.unsafe_token));
        syn::visit::visit_expr_unsafe(self, block);
    }

    fn visit_item_impl(&mut self, item: &'tree ItemImpl) {
        self.find_unsafe(item.unsafety.as_ref());
        syn::visit::visit_item_impl(self, item);
    }

    fn visit_item_trait(&mut self, item: &'tree ItemTrait) {
        self.find_unsafe(item.unsafety.as_ref());
        syn::visit::visit_item_trait(self, item);
    }

    fn visit_type_bare_fn(&mut self, function: &'tree TypeBareFn) {
        self.find_unsafe(function.unsafety.as_ref());
        syn::visit::visit_type_bare_fn(self, function);
    }
}

/// Whether the check reads a file: a Rust file that is neither built nor a sample.
fn is_read(path: &str) -> bool {
    path.ends_with(RUST_SUFFIX) && !path.contains(BUILT) && !path.starts_with(SAMPLES)
}

/// Whether a file is one of those that call the system, and so may write `unsafe`.
fn is_calling_the_system(path: &str) -> bool {
    CALLS_THE_SYSTEM.iter().any(|caller| path.ends_with(caller))
}

/// Report every place a file writes a form the code never writes, and fail where there is one or a file cannot be
/// read.
pub fn run(arguments: &[String], report: &mut Vec<String>) -> ExitCode {
    let files: Vec<String> = if arguments.is_empty() {
        every_rust_file()
    } else {
        arguments.to_vec()
    };
    let read: Vec<String> = files.into_iter().filter(|path| is_read(path)).collect();
    let (trees, reading) = read_trees(&read);
    for (path, tree) in &trees {
        let mut finder = FormFinder {
            may_write_unsafe: is_calling_the_system(path),
            found: Vec::new(),
        };
        finder.visit_file(tree);
        report.extend(
            finder
                .found
                .iter()
                .map(|(line, said)| format!("{path}:{line}: {said}")),
        );
    }
    exit_code(report, reading)
}
