// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The check of import groups (.claude/rules/RUST.md): each module's `use` lines stand in three blocks, in order, std's
//! first, then every other crate's, the workspace's own among them, then this crate's (`crate`, `self` and `super`),
//! each block one run of lines and the blocks a blank line apart, so that a file's head reads as a table of what it
//! uses. rustfmt sorts the lines inside each block; this check holds the blocks, which rustfmt does not.
//!
//! Run with no arguments, it reads every Rust file of `src/`; with files named, each of them. It prints each place a
//! block stands out of order or out of its run, and fails where it prints any.
// Every item another module uses says what its name and signature cannot (.claude/rules/RUST.md).
#![warn(missing_docs)]

use std::process::ExitCode;

use llamatron_checks::every_file;
use llamatron_names::words;
use proc_macro2::Span;
use syn::spanned::Spanned;
use syn::{Item, UseTree};

/// The folder read, a Rust file's suffix, and the samples of the checks' own tests, which break the rules on purpose.
const RUST_FOLDER: &str = words::SRC;
const SAMPLES: &str = "src/checks/tests/data/";
const RUST_SUFFIX: &str = ".rs";
/// The crates of the standard library, and the names of this crate's own paths.
const STANDARD_CRATES: [&str; 3] = [words::STD, words::CORE, words::ALLOC];
const OWN_PATHS: [&str; 3] = [words::CRATE, words::SELF, words::SUPER];
/// What a report says, and what the check exits with where it reports anything or cannot read a file.
const OUT_OF_ORDER: &str =
    "use stands after a later block: std's first, then other crates', then this crate's";
const BLOCK_APART: &str = "a block is split by a blank line: its use lines run together, a blank line between blocks only";
const NOT_APART: &str = "a block starts with no blank line after the block before it";
const UNREADABLE: &str = "cannot be read";
const UNPARSED: &str = "cannot be parsed";
const REPORTED: u8 = 1;
/// Two neighboring use lines, which the blocks are read between.
const PAIR: usize = 2;
const FAILED: u8 = 2;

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

/// A `use` line as the check reads it: its block, and the lines it starts and ends on, its attributes included.
struct UseLine {
    block: Block,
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
}

/// Each place a file's `use` lines break the blocks, by line, or why the file cannot be read.
fn breaks_of(path: &str) -> Result<Vec<(usize, &'static str)>, String> {
    let text = std::fs::read_to_string(path).map_err(|_| format!("{path}: {UNREADABLE}"))?;
    let tree =
        syn::parse_file(&text).map_err(|problem| format!("{path}: {UNPARSED}: {problem}"))?;
    let mut found = Vec::new();
    breaks_in(&tree.items, &mut found);
    Ok(found)
}

/// Report every place the files read break the blocks, and fail where there is one or a file cannot be read.
fn main() -> ExitCode {
    let named: Vec<String> = std::env::args().skip(1).collect();
    let files = if named.is_empty() {
        let mut every = Vec::new();
        every_file(std::path::Path::new(RUST_FOLDER), &mut every);
        every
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
                    println!("{path}:{line}: {why}");
                    reported = true;
                }
            }
            Err(problem) => {
                eprintln!("{problem}");
                unreadable = true;
            }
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
