// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The check that no two types of the workspace share a name (.claude/core/CODE.md, "The code"): every struct, enum and
//! trait of `src/` and `development/`, at any depth and in test code too, is named once. Type aliases and unions are
//! not counted. Every type of the window's crates under `src/ux/`, its aliases included, starts with `Ui`.
//!
//! Run with no arguments, it reads every Rust file of the workspace; with files named, each of them. It prints each
//! declaration of a name declared more than once, and fails where it prints any.

use std::collections::BTreeMap;
use std::process::ExitCode;

use syn::visit::Visit;
use syn::{Ident, ItemEnum, ItemStruct, ItemTrait, ItemType};

use crate::{every_rust_file, read_tree, BUILT, FAILED, REPORTED, RUST_SUFFIX, SAMPLES};

/// What a report says of a name declared more than once.
const DECLARED: &str = "is declared";
const NAME_EACH: &str = "times: name each for the thing it is";
/// The window's crates, whose every type starts with the window's prefix, and what a report says of one that does not.
const WINDOW_FOLDER: &str = "src/ux/";
const WINDOW_PREFIX: &str = "Ui";
const UNPREFIXED: &str = "is a type of the window's crates: its name starts with";

/// Where a type is declared: its file and line.
struct Declaration {
    path: String,
    line: usize,
}

/// The structs, enums and traits of a file, by name and line, at any depth; and its type aliases apart.
#[derive(Default)]
struct TypeNameFinder {
    found: Vec<(String, usize)>,
    aliases: Vec<(String, usize)>,
}

impl TypeNameFinder {
    /// Put a declared type's name among those found.
    fn push(&mut self, name: &Ident) {
        self.found
            .push((name.to_string(), name.span().start().line));
    }
}

impl<'tree> Visit<'tree> for TypeNameFinder {
    fn visit_item_struct(&mut self, item: &'tree ItemStruct) {
        self.push(&item.ident);
        syn::visit::visit_item_struct(self, item);
    }

    fn visit_item_enum(&mut self, item: &'tree ItemEnum) {
        self.push(&item.ident);
        syn::visit::visit_item_enum(self, item);
    }

    fn visit_item_trait(&mut self, item: &'tree ItemTrait) {
        self.push(&item.ident);
        syn::visit::visit_item_trait(self, item);
    }

    fn visit_item_type(&mut self, item: &'tree ItemType) {
        self.aliases
            .push((item.ident.to_string(), item.ident.span().start().line));
        syn::visit::visit_item_type(self, item);
    }
}

/// The types a file declares, by name and line, or why the file cannot be read.
fn types_of(path: &str) -> Result<TypeNameFinder, String> {
    let tree = read_tree(path)?;
    let mut finder = TypeNameFinder::default();
    finder.visit_file(&tree);
    Ok(finder)
}

/// Report every type of a window file, its aliases included, whose name lacks the window's prefix; say whether there is one.
fn report_unprefixed(path: &str, types: &TypeNameFinder, report: &mut Vec<String>) -> bool {
    if !path.contains(WINDOW_FOLDER) {
        return false;
    }
    let mut reported = false;
    for (name, line) in types.found.iter().chain(&types.aliases) {
        if !name.starts_with(WINDOW_PREFIX) {
            report.push(format!(
                "{path}:{line}: {name} {UNPREFIXED} {WINDOW_PREFIX}"
            ));
            reported = true;
        }
    }
    reported
}

/// Whether the check reads a file: a Rust file neither built nor a sample.
fn is_read(path: &str) -> bool {
    path.ends_with(RUST_SUFFIX) && !path.contains(BUILT) && !path.starts_with(SAMPLES)
}

/// Report every declaration of a name declared more than once, and say whether there is one.
fn report_shared_names(
    declarations: &BTreeMap<String, Vec<Declaration>>,
    report: &mut Vec<String>,
) -> bool {
    let mut reported = false;
    for (name, places) in declarations {
        let count = places.len();
        if count == 1 {
            continue;
        }
        for place in places {
            let Declaration { path, line } = place;
            report.push(format!(
                "{path}:{line}: {name} {DECLARED} {count} {NAME_EACH}"
            ));
        }
        reported = true;
    }
    reported
}

/// Report every declaration of a type name declared more than once, and every window type without its prefix; fail
/// where there is one or a file cannot be read.
pub fn run(arguments: &[String], report: &mut Vec<String>) -> ExitCode {
    let files = if arguments.is_empty() {
        every_rust_file()
    } else {
        arguments.to_vec()
    };
    let mut declarations: BTreeMap<String, Vec<Declaration>> = BTreeMap::new();
    let mut unreadable = false;
    let mut unprefixed = false;
    for path in files.iter().filter(|path| is_read(path)) {
        match types_of(path) {
            Ok(types) => {
                unprefixed |= report_unprefixed(path, &types, report);
                for (name, line) in types.found {
                    let path = path.clone();
                    declarations
                        .entry(name)
                        .or_default()
                        .push(Declaration { path, line });
                }
            }
            Err(problem) => {
                eprintln!("{problem}");
                unreadable = true;
            }
        }
    }
    let shared = report_shared_names(&declarations, report);
    if unreadable {
        ExitCode::from(FAILED)
    } else if shared || unprefixed {
        ExitCode::from(REPORTED)
    } else {
        ExitCode::SUCCESS
    }
}
