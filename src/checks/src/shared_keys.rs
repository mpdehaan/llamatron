// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The check that every key doing the same job on many pages is written once (.claude/rules/STYLE.md, S19): no two
//! bindings of the key table hold the same keys, legend name and word. A page that needs a key another class already
//! binds uses that one entry, so that a change to it reaches every page; a copy would drift from it unseen.
//!
//! Run with no arguments, it reads the key table, `src/tracker/src/tables/keybindings.rs`; with a file named, that
//! file. It prints each binding that repeats an earlier one, with the one it repeats, and fails where it prints any.
// Every item another module uses says what its name and signature cannot (.claude/rules/RUST.md).
#![warn(missing_docs)]

use std::collections::BTreeMap;
use std::process::ExitCode;

use llamatron_checks::FAILED;
use llamatron_checks::REPORTED;
use llamatron_checks::UNPARSED;
use llamatron_checks::UNREADABLE;
use quote::ToTokens;
use syn::{Item, ItemMod, ItemStatic};

/// The key table, which holds every binding of the tracker.
const KEY_TABLE: &str = "src/tracker/src/tables/keybindings.rs";
/// The type every binding of the table has.
const BINDING_TYPE: &str = "Binding";
/// How a report joins a class and a binding's name, and what it says of a copy.
const PATH_JOINER: &str = "::";
const REPEATS: &str = "repeats the keys and word of";
const USE_IT: &str = "write `pub use` of the one entry instead";

/// A binding where the table writes it: its class, its name and its line.
struct Written {
    place: String,
    line: usize,
}

/// The bindings of one class, each by what it binds (its value as written, spaces aside), into the bindings seen.
fn read_class(class: &ItemMod, seen: &mut BTreeMap<String, Vec<Written>>) {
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

/// Every binding of the table written more than once, each copy after the first reported with the first.
fn copies(tree: &syn::File) -> Vec<String> {
    let mut seen = BTreeMap::new();
    for item in &tree.items {
        if let Item::Mod(class) = item {
            read_class(class, &mut seen);
        }
    }
    let mut reports = Vec::new();
    for written in seen.values() {
        let Some((first, rest)) = written.split_first() else {
            continue;
        };
        for copy in rest {
            reports.push((
                copy.line,
                format!("{} {REPEATS} {}: {USE_IT}", copy.place, first.place),
            ));
        }
    }
    reports.sort();
    reports
        .into_iter()
        .map(|(line, text)| format!("{line}: {text}"))
        .collect()
}

fn main() -> ExitCode {
    let path = std::env::args()
        .nth(1)
        .unwrap_or_else(|| KEY_TABLE.to_string());
    let Ok(text) = std::fs::read_to_string(&path) else {
        eprintln!("{path}: {UNREADABLE}");
        return ExitCode::from(FAILED);
    };
    let Ok(tree) = syn::parse_file(&text) else {
        eprintln!("{path}: {UNPARSED}");
        return ExitCode::from(FAILED);
    };
    let reports = copies(&tree);
    for report in &reports {
        println!("{path}:{report}");
    }
    if reports.is_empty() {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(REPORTED)
    }
}
