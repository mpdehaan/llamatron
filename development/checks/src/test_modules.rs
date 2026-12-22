// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The modules that the program's files declare only for the tests, each in a file of its own, and which files are
//! theirs.

use std::path::{Path, PathBuf, MAIN_SEPARATOR};

use syn::visit::{self, Visit};
use syn::ItemMod;

use crate::{is_testing_item, rust_names, RUST_SUFFIX};

/// The modules built only for the tests, each by its folder's path, which with a Rust file's suffix is its file's too.
#[derive(Default)]
pub(crate) struct TestModules {
    paths: Vec<String>,
}

impl TestModules {
    /// The modules some files declare only for the tests, or only for the crates' feature for them.
    pub(crate) fn from_files(trees: &[(&str, syn::File)]) -> TestModules {
        let mut modules = TestModules::default();
        for (path, tree) in trees {
            let mut finder = ModuleFinder {
                path,
                modules: &mut modules,
            };
            finder.visit_file(tree);
        }
        modules
    }

    /// Add a module by its name and the file that declares it.
    pub(crate) fn add(&mut self, declaring: &str, module: &str) {
        let folder = modules_folder(declaring);
        self.paths.push(folder.join(module).display().to_string());
    }

    /// Whether a file is one of the modules', or a module's inside one.
    pub(crate) fn has_file(&self, path: &str) -> bool {
        self.paths.iter().any(|module| {
            path.strip_prefix(module.as_str())
                .is_some_and(|rest| rest == RUST_SUFFIX || rest.starts_with(MAIN_SEPARATOR))
        })
    }
}

/// One file's modules built only for the tests, added to the rest.
struct ModuleFinder<'modules> {
    path: &'modules str,
    modules: &'modules mut TestModules,
}

impl<'tree> Visit<'tree> for ModuleFinder<'_> {
    fn visit_item_mod(&mut self, module: &'tree ItemMod) {
        if !is_testing_item(&module.attrs) {
            visit::visit_item_mod(self, module);
        } else if module.content.is_none() {
            self.modules.add(self.path, &module.ident.to_string());
        }
    }
}

/// The folder that holds the files of the modules a file declares: a crate's root's or a `mod.rs`'s own folder, else
/// the folder of the file's name.
fn modules_folder(path: &str) -> PathBuf {
    let file = Path::new(path);
    let parent = file.parent().unwrap_or(file);
    let is_root = [
        rust_names::MOD_FILE,
        rust_names::LIB_FILE,
        rust_names::MAIN_FILE,
    ]
    .iter()
    .any(|root| file.ends_with(root));
    match file.file_stem() {
        Some(stem) if !is_root => parent.join(stem),
        _ => parent.to_path_buf(),
    }
}
