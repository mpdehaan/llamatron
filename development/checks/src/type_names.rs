// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The check that no two types of the workspace share a name (CLAUDE.md, "Structure"): every struct, enum and trait
//! of `src/` and `development/`, at any depth and in test code too, is named once. Type aliases and unions are not
//! counted.
//!
//! Run with no arguments, it reads every Rust file of the workspace; with files named, each of them. It prints each
//! declaration of a name declared more than once, and fails where it prints any.

use std::collections::BTreeMap;
use std::process::ExitCode;

use syn::visit::Visit;
use syn::{Ident, ItemEnum, ItemStruct, ItemTrait};

use crate::{every_rust_file, BUILT, FAILED, REPORTED, RUST_SUFFIX, SAMPLES, UNPARSED, UNREADABLE};

/// What a report says of a name declared more than once.
const DECLARED: &str = "is declared";
const NAME_EACH: &str = "times: name each for the thing it is";

/// Where a type is declared: its file and line.
struct Declaration {
    path: String,
    line: usize,
}

/// The structs, enums and traits of a file, by name and line, at any depth.
#[derive(Default)]
struct TypeNameFinder {
    found: Vec<(String, usize)>,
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
}

/// The types a file declares, by name and line, or why the file cannot be read.
fn types_of(path: &str) -> Result<Vec<(String, usize)>, String> {
    let text = std::fs::read_to_string(path).map_err(|_| format!("{path}: {UNREADABLE}"))?;
    let tree =
        syn::parse_file(&text).map_err(|problem| format!("{path}: {UNPARSED}: {problem}"))?;
    let mut finder = TypeNameFinder::default();
    finder.visit_file(&tree);
    Ok(finder.found)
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

/// Report every declaration of a type name declared more than once; fail where there is one or a file cannot be read.
pub fn run(arguments: &[String], report: &mut Vec<String>) -> ExitCode {
    let files = if arguments.is_empty() {
        every_rust_file()
    } else {
        arguments.to_vec()
    };
    let mut declarations: BTreeMap<String, Vec<Declaration>> = BTreeMap::new();
    let mut unreadable = false;
    for path in files.iter().filter(|path| is_read(path)) {
        match types_of(path) {
            Ok(found) => {
                for (name, line) in found {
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
    } else if shared {
        ExitCode::from(REPORTED)
    } else {
        ExitCode::SUCCESS
    }
}
