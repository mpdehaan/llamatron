// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The check that every key doing the same job on many pages is written once (.claude/rules/STYLE.md, S19): no two
//! bindings of the key table hold the same keys, legend name and word. A page that needs a key another class already
//! binds uses that one entry, so that a change to it reaches every page; a copy would drift from it unseen.
//!
//! Run with no arguments, it reads every file of the key table, `src/tracker/src/tables/keybindings/`, together, so
//! that a copy in one area's file of a binding in another's is found; with files named, those files together. It prints
//! each binding that repeats an earlier one, with the one it repeats, and fails where it prints any.
// Every item another module uses says what its name and signature cannot (.claude/rules/RUST.md).
#![warn(missing_docs)]

use std::collections::BTreeMap;
use std::process::ExitCode;

use llamatron_checks::FAILED;
use llamatron_checks::REPORTED;
use llamatron_checks::UNPARSED;
use llamatron_checks::UNREADABLE;
use llamatron_names::workspace::RUST_EXTENSION;
use quote::ToTokens;
use syn::{Item, ItemMod, ItemStatic};

/// The key table's folder, whose files hold every binding of the tracker.
const KEY_TABLE: &str = "src/tracker/src/tables/keybindings";
/// The type every binding of the table has.
const BINDING_TYPE: &str = "Binding";
/// How a report joins a class and a binding's name, and what it says of a copy.
const PATH_JOINER: &str = "::";
const REPEATS: &str = "repeats the keys and word of";
const USE_IT: &str = "write `pub use` of the one entry instead";

/// A binding where the table writes it: its file, its class, its name and its line.
struct Written {
    file: String,
    place: String,
    line: usize,
}

/// One file of the table, read: its path and its syntax tree.
struct TableFile {
    path: String,
    tree: syn::File,
}

/// The bindings of one class of a file, each by what it binds (its value as written, spaces aside), into the bindings
/// seen.
fn read_class(file: &str, class: &ItemMod, seen: &mut BTreeMap<String, Vec<Written>>) {
    let Some((_, items)) = &class.content else {
        return;
    };
    for item in items {
        let Item::Static(binding) = item else {
            continue;
        };
        if is_binding(binding) {
            let value = binding.expr.to_token_stream().to_string();
            let written = Written {
                file: file.to_string(),
                place: [class.ident.to_string(), binding.ident.to_string()].join(PATH_JOINER),
                line: binding.ident.span().start().line,
            };
            seen.entry(value).or_default().push(written);
        }
    }
}

/// Whether a static is a binding, rather than a class's list of them or its description.
fn is_binding(item: &ItemStatic) -> bool {
    item.ty.to_token_stream().to_string() == BINDING_TYPE
}

/// Every binding of the table's files written more than once, each copy after the first reported with the first, as
/// `path:line: what`.
fn copies(files: &[TableFile]) -> Vec<String> {
    let mut seen = BTreeMap::new();
    for file in files {
        for item in &file.tree.items {
            if let Item::Mod(class) = item {
                read_class(&file.path, class, &mut seen);
            }
        }
    }
    let mut reports = Vec::new();
    for written in seen.values() {
        let Some((first, rest)) = written.split_first() else {
            continue;
        };
        for copy in rest {
            let text = format!("{} {REPEATS} {}: {USE_IT}", copy.place, first.place);
            reports.push((copy.file.clone(), copy.line, text));
        }
    }
    reports.sort();
    reports
        .into_iter()
        .map(|(file, line, text)| format!("{file}:{line}: {text}"))
        .collect()
}

/// The table's files: those named, or every file of its folder, in order.
fn table_paths() -> Vec<String> {
    let named: Vec<String> = std::env::args().skip(1).collect();
    if !named.is_empty() {
        return named;
    }
    let entries = std::fs::read_dir(KEY_TABLE).into_iter().flatten().flatten();
    let mut paths: Vec<String> = entries
        .map(|entry| entry.path())
        .filter(|path| {
            path.extension()
                .is_some_and(|extension| extension == RUST_EXTENSION)
        })
        .map(|path| path.to_string_lossy().to_string())
        .collect();
    paths.sort();
    paths
}

/// A file of the table read and parsed, or why it could not be.
fn read_file(path: &str) -> Result<TableFile, String> {
    let text = std::fs::read_to_string(path).map_err(|_| format!("{path}: {UNREADABLE}"))?;
    let tree = syn::parse_file(&text).map_err(|_| format!("{path}: {UNPARSED}"))?;
    Ok(TableFile {
        path: path.to_string(),
        tree,
    })
}

fn main() -> ExitCode {
    let mut files = Vec::new();
    for path in table_paths() {
        match read_file(&path) {
            Ok(file) => files.push(file),
            Err(problem) => {
                eprintln!("{problem}");
                return ExitCode::from(FAILED);
            }
        }
    }
    let reports = copies(&files);
    for report in &reports {
        println!("{report}");
    }
    if reports.is_empty() {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(REPORTED)
    }
}
