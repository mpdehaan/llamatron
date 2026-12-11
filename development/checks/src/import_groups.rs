// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The check of import groups (CLAUDE.md): each module's `use` lines stand in three blocks, in order, std's
//! first, then every other crate's, the workspace's own among them, then this crate's (`crate`, `self` and `super`),
//! each block one run of lines and the blocks a blank line apart, so that a file's head reads as a table of what it
//! uses. rustfmt sorts the lines inside each block; this check holds the blocks, which rustfmt does not. Within a run,
//! a module's names stand on one `use` line, so that a reader finds everything taken from a module in one place; a
//! line under an attribute stands alone, since its attribute is its own. A file takes no name through its parent
//! module that the parent only imports: it imports the name from where it is defined. A crate's prelude holds only
//! names more than a quarter of its files use, and no file imports a prelude name by its own path (`preludes`).
//!
//! Run with no arguments, it reads every Rust file of `src/`; with files named, each of them. It prints each place a
//! block stands out of order or out of its run, and fails where it prints any.

use std::process::ExitCode;

use proc_macro2::Span;
use syn::spanned::Spanned;
use syn::{Item, ItemUse, UseTree, Visibility};

use crate::parent_imports::taken_through_parent;
use crate::preludes::prelude_breaks;
use crate::{
    every_rust_file, rust_names, FAILED, REPORTED, RUST_SUFFIX, SAMPLES, UNPARSED, UNREADABLE,
};

/// The crates of the standard library, and the names of this crate's own paths.
const STANDARD_CRATES: [&str; 3] = [rust_names::STD, rust_names::CORE, rust_names::ALLOC];
const OWN_PATHS: [&str; 3] = [rust_names::CRATE, rust_names::SELF, rust_names::SUPER];
/// What a report says, and what the check exits with where it reports anything or cannot read a file.
const OUT_OF_ORDER: &str =
    "use stands after a later block: std's first, then other crates', then this crate's";
const BLOCK_APART: &str = "a block is split by a blank line: its use lines run together, a blank line between blocks only";
const NOT_APART: &str = "a block starts with no blank line after the block before it";
const MODULE_TWICE: &str = "a module is named on an earlier use line: its names stand on one line";
const THROUGH_PARENT: &str =
    "a name is taken through the parent module, which only imports it: import it from where it is defined";
/// What stands between the names of a path.
const PATH_JOINT: &str = "::";
/// Two neighboring use lines, which the blocks are read between.
const PAIR: usize = 2;

/// The three blocks of `use` lines, in their order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Block {
    Standard,
    OtherCrates,
    OwnCrate,
}

/// The block a `use` line belongs to, by the first name of its path.
fn block_of(tree: &UseTree) -> Block {
    let first = match tree {
        UseTree::Path(path) => path.ident.to_string(),
        UseTree::Name(name) => name.ident.to_string(),
        UseTree::Rename(rename) => rename.ident.to_string(),
        UseTree::Glob(_) | UseTree::Group(_) => String::new(),
    };
    if STANDARD_CRATES.contains(&first.as_str()) {
        Block::Standard
    } else if OWN_PATHS.contains(&first.as_str()) {
        Block::OwnCrate
    } else {
        Block::OtherCrates
    }
}

/// Who may use what a `use` line names, which two lines of one module may differ in.
#[derive(Clone, Copy, PartialEq, Eq)]
enum UseVisibility {
    Private,
    Public,
    Restricted,
}

/// Who may use what a `use` line names.
fn reach_of(visibility: &Visibility) -> UseVisibility {
    match visibility {
        Visibility::Inherited => UseVisibility::Private,
        Visibility::Public(_) => UseVisibility::Public,
        Visibility::Restricted(_) => UseVisibility::Restricted,
    }
}

/// The module a `use` line takes its names from, by its path up to the names; nothing where it names a crate alone.
fn module_of(tree: &UseTree) -> Option<String> {
    let mut names = Vec::new();
    let mut rest = tree;
    while let UseTree::Path(path) = rest {
        names.push(path.ident.to_string());
        rest = &path.tree;
    }
    if names.is_empty() {
        return None;
    }
    Some(names.join(PATH_JOINT))
}

/// The module a `use` line is held to one line of, with who may use its names; nothing for a line under an attribute.
fn held_module(used: &ItemUse) -> Option<(UseVisibility, String)> {
    if !used.attrs.is_empty() {
        return None;
    }
    let module = module_of(&used.tree)?;
    Some((reach_of(&used.vis), module))
}

/// A `use` line as the check reads it: its block, the module it is held to one line of, and the lines it starts and
/// ends on, its attributes included.
struct UseLine {
    block: Block,
    module: Option<(UseVisibility, String)>,
    first: usize,
    last: usize,
}

/// The runs of `use` lines among a module's items, each run the `use` items that follow one another with no other item
/// between them, in their order.
fn use_runs(items: &[Item]) -> Vec<Vec<UseLine>> {
    let mut runs: Vec<Vec<UseLine>> = vec![Vec::new()];
    for item in items {
        let Item::Use(used) = item else {
            runs.push(Vec::new());
            continue;
        };
        let start: Span = used
            .attrs
            .first()
            .map_or(used.span(), |attribute| attribute.span());
        let line = UseLine {
            block: block_of(&used.tree),
            module: held_module(used),
            first: start.start().line,
            last: used.span().end().line,
        };
        if let Some(run) = runs.last_mut() {
            run.push(line);
        }
    }
    runs.retain(|run| !run.is_empty());
    runs
}

/// Each place in a module, and the modules inside it, where its `use` lines break the blocks, by line.
fn breaks_in(items: &[Item], found: &mut Vec<(usize, &'static str)>) {
    for run in use_runs(items) {
        breaks_in_run(&run, found);
    }
    for item in items {
        if let Item::Mod(module) = item {
            if let Some((_, inner)) = &module.content {
                breaks_in(inner, found);
            }
        }
    }
}

/// Each place in one run of `use` lines where the blocks break, by line.
fn breaks_in_run(lines: &[UseLine], found: &mut Vec<(usize, &'static str)>) {
    for pair in lines.windows(PAIR) {
        let [before, after] = pair else { continue };
        let apart = after.first > before.last + 1;
        if after.block < before.block {
            found.push((after.first, OUT_OF_ORDER));
        } else if after.block == before.block && apart {
            found.push((after.first, BLOCK_APART));
        } else if after.block > before.block && !apart {
            found.push((after.first, NOT_APART));
        }
    }
    let mut seen: Vec<&(UseVisibility, String)> = Vec::new();
    for line in lines {
        let Some(module) = &line.module else { continue };
        if seen.contains(&module) {
            found.push((line.first, MODULE_TWICE));
        }
        seen.push(module);
    }
}

/// Each place a file's `use` lines break the blocks, by line, or why the file cannot be read.
fn breaks_of(path: &str) -> Result<Vec<(usize, &'static str)>, String> {
    let text = std::fs::read_to_string(path).map_err(|_| format!("{path}: {UNREADABLE}"))?;
    let tree =
        syn::parse_file(&text).map_err(|problem| format!("{path}: {UNPARSED}: {problem}"))?;
    let mut found = Vec::new();
    breaks_in(&tree.items, &mut found);
    for (line, _name) in taken_through_parent(path, &tree.items) {
        found.push((line, THROUGH_PARENT));
    }
    Ok(found)
}

/// Report every place the files read break the blocks, and fail where there is one or a file cannot be read.
pub fn run(arguments: &[String], report: &mut Vec<String>) -> ExitCode {
    let named: Vec<String> = arguments.to_vec();
    let files = if named.is_empty() {
        every_rust_file()
    } else {
        named
    };
    let (mut reported, mut unreadable) = (false, false);
    for path in files
        .iter()
        .filter(|path| path.ends_with(RUST_SUFFIX) && !path.starts_with(SAMPLES))
    {
        match breaks_of(path) {
            Ok(found) => {
                for (line, why) in found {
                    report.push(format!("{path}:{line}: {why}"));
                    reported = true;
                }
            }
            Err(problem) => {
                eprintln!("{problem}");
                unreadable = true;
            }
        }
    }
    let read: Vec<String> = files
        .iter()
        .filter(|path| !path.starts_with(SAMPLES))
        .cloned()
        .collect();
    for (path, line, why) in prelude_breaks(&read) {
        report.push(format!("{path}:{line}: {why}"));
        reported = true;
    }
    if unreadable {
        ExitCode::from(FAILED)
    } else if reported {
        ExitCode::from(REPORTED)
    } else {
        ExitCode::SUCCESS
    }
}
