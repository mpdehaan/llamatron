// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The names a file takes through its parent module which the parent only imports (.claude/rules/RUST.md, RU12): a
//! file imports a name from where it is defined, so that a reader sees where it comes from, and so that a parent's
//! own imports are only what the parent uses.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use llamatron_names::rust_names;
use syn::{Item, ItemUse, UseTree, Visibility};

use crate::RUST_SUFFIX;

/// The files that hold a folder's own module, the first there is being the parent of the folder's other files.
const FOLDER_FILES: [&str; 3] = [
    rust_names::MOD_FILE,
    rust_names::LIB_FILE,
    rust_names::MAIN_FILE,
];

/// The file of the module a folder's files are the children of: the folder's own module file, or the file beside
/// the folder that has its name.
fn folder_module(folder: &Path) -> Option<PathBuf> {
    let inside = FOLDER_FILES.iter().map(|name| folder.join(name));
    let beside = folder.with_extension(RUST_SUFFIX.trim_start_matches(rust_names::SUFFIX_DOT));
    inside.chain([beside]).find(|file| file.is_file())
}

/// The file of a file's parent module, where there is one.
fn parent_file(path: &Path) -> Option<PathBuf> {
    let folder = path.parent()?;
    let name = path.file_name()?.to_str()?;
    if FOLDER_FILES.contains(&name) {
        return folder_module(folder.parent()?);
    }
    folder_module(folder)
}

/// The names a `use` tree brings into its module, a renamed one by its new name; a glob's are not known.
fn names_brought(tree: &UseTree, names: &mut BTreeSet<String>) {
    match tree {
        UseTree::Path(path) => names_brought(&path.tree, names),
        UseTree::Name(name) => {
            names.insert(name.ident.to_string());
        }
        UseTree::Rename(rename) => {
            names.insert(rename.rename.to_string());
        }
        UseTree::Group(group) => {
            for inner in &group.items {
                names_brought(inner, names);
            }
        }
        UseTree::Glob(_) => {}
    }
}

/// The names a module only imports: those of its `use` lines that no other module may use.
fn only_imported(items: &[Item]) -> BTreeSet<String> {
    let mut names = BTreeSet::new();
    for item in items {
        let Item::Use(used) = item else { continue };
        if matches!(used.vis, Visibility::Inherited) {
            names_brought(&used.tree, &mut names);
        }
    }
    names
}

/// The first names a `use` tree takes from the module it starts in, such as the `Thing` and `part` of
/// `{Thing, part::Other}`.
fn first_names(tree: &UseTree, names: &mut Vec<String>) {
    match tree {
        UseTree::Path(path) => names.push(path.ident.to_string()),
        UseTree::Name(name) => names.push(name.ident.to_string()),
        UseTree::Rename(rename) => names.push(rename.ident.to_string()),
        UseTree::Group(group) => {
            for inner in &group.items {
                first_names(inner, names);
            }
        }
        UseTree::Glob(_) => {}
    }
}

/// The names a `use` line takes from the parent module, none where it starts elsewhere.
fn taken_from_parent(used: &ItemUse) -> Vec<String> {
    let mut names = Vec::new();
    if let UseTree::Path(path) = &used.tree {
        if path.ident == rust_names::SUPER {
            first_names(&path.tree, &mut names);
        }
    }
    names
}

/// The lines of a file's own `use` lines that take a name through the parent module which the parent only imports,
/// each with the first such name; none where the parent's file is not found or cannot be read.
pub fn taken_through_parent(path: &str, items: &[Item]) -> Vec<(usize, String)> {
    let parent = parent_file(Path::new(path));
    let text = parent.and_then(|file| std::fs::read_to_string(file).ok());
    let Some(tree) = text.and_then(|text| syn::parse_file(&text).ok()) else {
        return Vec::new();
    };
    let imported = only_imported(&tree.items);
    let mut found = Vec::new();
    for item in items {
        let Item::Use(used) = item else { continue };
        let taken = taken_from_parent(used);
        if let Some(name) = taken.into_iter().find(|name| imported.contains(name)) {
            found.push((syn::spanned::Spanned::span(used).start().line, name));
        }
    }
    found
}
