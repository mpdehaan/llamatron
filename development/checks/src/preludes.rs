// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The check of a crate's prelude (.claude/rules/RUST.md, RU12): a crate's `prelude.rs` holds only names that more than
//! a quarter of the crate's files use, and a file that takes a prelude name takes it from the prelude, never by the
//! name's own path, so that the prelude stays the few names nearly every file needs and each is found in one place.

use proc_macro2::{TokenStream, TokenTree};
use syn::{Item, UseTree};

/// The ending of a crate's prelude file, and its own name, which is cut from it to find the crate's files.
const PRELUDE_FILE: &str = "src/prelude.rs";
const PRELUDE_FILE_NAME: &str = "prelude.rs";
/// The folder of a crate's programs, each a crate of its own that cannot take the library's prelude.
const PROGRAMS: &str = "/bin/";
/// The share of a crate's files, as a divisor, that a prelude name must be used in more than.
const QUARTER: usize = 4;
/// What the check reports.
const BY_OWN_PATH: &str = "a prelude name is imported by its own path: take it from the prelude";
const TOO_FEW: &str =
    "a prelude name fewer than a quarter of the crate's files use: import it where it is used";
/// What stands between the names of a path.
const PATH_JOINT: &str = "::";

/// One name of a prelude: its whole path, the name a file uses, and its line in the prelude.
struct PreludeName {
    path: String,
    name: String,
    line: usize,
}

/// A path's next name added to it.
fn joined(prefix: &str, name: &syn::Ident) -> String {
    if prefix.is_empty() {
        return name.to_string();
    }
    [prefix, &name.to_string()].join(PATH_JOINT)
}

/// Every whole path a `use` tree names, each with the name it brings in and its line; a glob names none.
fn paths_of(tree: &UseTree, prefix: &str, found: &mut Vec<PreludeName>) {
    match tree {
        UseTree::Path(path) => paths_of(&path.tree, &joined(prefix, &path.ident), found),
        UseTree::Name(name) => found.push(PreludeName {
            path: joined(prefix, &name.ident),
            name: name.ident.to_string(),
            line: name.ident.span().start().line,
        }),
        UseTree::Rename(rename) => found.push(PreludeName {
            path: joined(prefix, &rename.ident),
            name: rename.rename.to_string(),
            line: rename.ident.span().start().line,
        }),
        UseTree::Group(group) => group
            .items
            .iter()
            .for_each(|inner| paths_of(inner, prefix, found)),
        UseTree::Glob(_) => {}
    }
}

/// Every path a file's `use` lines name, in its modules too, with its line.
fn imported_paths(items: &[Item], found: &mut Vec<PreludeName>) {
    for item in items {
        match item {
            Item::Use(used) => paths_of(&used.tree, "", found),
            Item::Mod(module) => {
                if let Some((_, inner)) = &module.content {
                    imported_paths(inner, found);
                }
            }
            _ => {}
        }
    }
}

/// Whether a stream of tokens names an identifier anywhere, inside its groups too.
fn names(tokens: TokenStream, name: &str) -> bool {
    tokens.into_iter().any(|token| match token {
        TokenTree::Ident(ident) => ident == name,
        TokenTree::Group(group) => names(group.stream(), name),
        TokenTree::Literal(_) | TokenTree::Punct(_) => false,
    })
}

/// A file of a crate as the prelude check reads it: its path, the paths its `use` lines name and its tokens.
struct CrateFile {
    path: String,
    imported: Vec<PreludeName>,
    tokens: TokenStream,
}

/// The file read for the check; None for a file that cannot be read or parsed, which the import check reports.
fn crate_file(path: &str) -> Option<CrateFile> {
    let text = std::fs::read_to_string(path).ok()?;
    let tree = syn::parse_file(&text).ok()?;
    let mut imported = Vec::new();
    imported_paths(&tree.items, &mut imported);
    Some(CrateFile {
        path: path.to_string(),
        imported,
        tokens: text.parse().ok()?,
    })
}

/// Each place one crate's prelude breaks RU12: a name its files import by its own path, and a name too few use.
fn breaks_of_prelude(prelude: &str, files: &[String]) -> Vec<(String, usize, &'static str)> {
    let mut found = Vec::new();
    let Some(read) = crate_file(prelude) else {
        return found;
    };
    let crate_root = prelude.trim_end_matches(PRELUDE_FILE_NAME);
    let others: Vec<CrateFile> = files
        .iter()
        .filter(|path| path.starts_with(crate_root) && path.as_str() != prelude)
        .filter(|path| !path.contains(PROGRAMS))
        .filter_map(|path| crate_file(path))
        .collect();
    for name in &read.imported {
        for file in &others {
            let by_path = file.imported.iter().filter(|taken| taken.path == name.path);
            found.extend(by_path.map(|taken| (file.path.clone(), taken.line, BY_OWN_PATH)));
        }
        let users = others
            .iter()
            .filter(|file| names(file.tokens.clone(), &name.name))
            .count();
        if users * QUARTER <= others.len() {
            found.push((prelude.to_string(), name.line, TOO_FEW));
        }
    }
    found
}

/// Each place a crate's prelude breaks RU12, among the files read, by file and line.
pub fn prelude_breaks(files: &[String]) -> Vec<(String, usize, &'static str)> {
    let preludes = files.iter().filter(|path| path.ends_with(PRELUDE_FILE));
    preludes
        .flat_map(|prelude| breaks_of_prelude(prelude, files))
        .collect()
}
