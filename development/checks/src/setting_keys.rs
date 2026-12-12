// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The check that every declared setting is listed by an object (CLAUDE.md, "Objects"): each static declaring a
//! setting, a ramp's settings or a shape's is named by code of its own crate that builds an object's entries or layout,
//! directly or through a constant or static that code names, since a setting no object lists is one nothing reads or
//! writes. An optional setting, which plays nothing of its own when left out, names no default.
//!
//! Run with no arguments, it reads every Rust file of `src/` but the tests, each crate on its own; with files named,
//! those files together, as one crate. It prints each declaration it finds unlisted or optional with a default, and
//! fails where it prints any.

use std::collections::{BTreeMap, BTreeSet};
use std::process::ExitCode;

use proc_macro2::{TokenStream, TokenTree};
use quote::ToTokens;
use syn::visit::Visit;
use syn::{ImplItemConst, ImplItemFn, ItemConst, ItemFn, ItemMod, ItemStatic, Type};

use crate::{exit_code, is_test_only, program_files, read_trees, rust_names};

/// The types of a static that declares settings: one setting, under its name before and after it took the shorter
/// one, a ramp's three and a shape's four.
const DECLARATION_TYPES: [&str; 4] = [
    "SettingDeclaration",
    "Setting",
    "RampSettings",
    "ShapeSettings",
];
/// The types whose naming in a function makes it code that lists settings: an object's entry and its layout.
const LISTING_TYPES: [&str; 2] = ["ObjectSetting", "ObjectLayout"];
/// How a declaration says its setting is optional, and names a default.
const OPTIONAL: &str = rust_names::OPTIONAL;
const DEFAULTING: &str = rust_names::DEFAULTING_TO;
/// Where a crate's own source starts in a file's path.
const CRATE_SOURCE: &str = "/src/";
/// What a report says.
const UNLISTED: &str =
    "is a declared setting no object lists: list it in its object's layout or delete it";
const OPTIONAL_WITH_DEFAULT: &str =
    "is optional and names a default: an optional setting plays nothing of its own";
const NO_LONGER_FOUND: &str =
    "is listed as optional with a default but no longer is: take it off the list";
/// The optional settings that still name a default, each by its file and name, each waiting for the user's yes to keep
/// its default or to play nothing of its own.
const OPTIONAL_WITH_DEFAULT_WAITING: [(&str, &str); 2] = [
    ("src/model/src/objects/generators/accompaniment.rs", "STYLE"),
    ("src/model/src/objects/generators/accompaniment.rs", "CELL"),
];

/// A static declaring settings: its name and line, and whether it is optional and names a default.
struct DeclaredStatic {
    name: String,
    line: usize,
    is_optional_with_default: bool,
}

/// What a crate's files declare and list.
#[derive(Default)]
struct CrateSettings {
    declared: Vec<(String, DeclaredStatic)>,
    /// The names code that lists settings names.
    listed: BTreeSet<String>,
    /// Each constant and static by name, with the names its value names.
    values: BTreeMap<String, BTreeSet<String>>,
}

/// Every name a stream of tokens holds, at any depth.
fn names_in(tokens: TokenStream, names: &mut BTreeSet<String>) {
    for token in tokens {
        match token {
            TokenTree::Ident(name) => {
                names.insert(name.to_string());
            }
            TokenTree::Group(group) => names_in(group.stream(), names),
            _ => {}
        }
    }
}

/// The reader of one file into its crate's settings.
struct SettingsReader<'a> {
    path: &'a str,
    settings: &'a mut CrateSettings,
}

impl SettingsReader<'_> {
    /// Put a function's names among those listed, where it builds an object's entries or layout.
    fn read_function(&mut self, tokens: TokenStream) {
        let mut names = BTreeSet::new();
        names_in(tokens, &mut names);
        if LISTING_TYPES.iter().any(|listing| names.contains(*listing)) {
            self.settings.listed.extend(names);
        }
    }

    /// Note a constant or static by name with the names its value names.
    fn read_value(&mut self, name: String, value: TokenStream) {
        let mut names = BTreeSet::new();
        names_in(value, &mut names);
        self.settings.values.entry(name).or_default().extend(names);
    }
}

impl<'tree> Visit<'tree> for SettingsReader<'_> {
    fn visit_item_mod(&mut self, module: &'tree ItemMod) {
        if !is_test_only(&module.attrs) {
            syn::visit::visit_item_mod(self, module);
        }
    }

    fn visit_item_fn(&mut self, function: &'tree ItemFn) {
        self.read_function(function.to_token_stream());
        syn::visit::visit_item_fn(self, function);
    }

    fn visit_impl_item_fn(&mut self, function: &'tree ImplItemFn) {
        self.read_function(function.to_token_stream());
        syn::visit::visit_impl_item_fn(self, function);
    }

    fn visit_item_const(&mut self, constant: &'tree ItemConst) {
        self.read_value(constant.ident.to_string(), constant.expr.to_token_stream());
    }

    fn visit_impl_item_const(&mut self, constant: &'tree ImplItemConst) {
        self.read_value(constant.ident.to_string(), constant.expr.to_token_stream());
    }

    fn visit_item_static(&mut self, declared: &'tree ItemStatic) {
        let name = declared.ident.to_string();
        self.read_value(name.clone(), declared.expr.to_token_stream());
        let Type::Path(declared_type) = declared.ty.as_ref() else {
            return;
        };
        let type_name = declared_type
            .path
            .segments
            .last()
            .map(|segment| segment.ident.to_string());
        if !type_name.is_some_and(|name| DECLARATION_TYPES.contains(&name.as_str())) {
            return;
        }
        let mut value_names = BTreeSet::new();
        names_in(declared.expr.to_token_stream(), &mut value_names);
        let declaration = DeclaredStatic {
            name,
            line: declared.ident.span().start().line,
            is_optional_with_default: value_names.contains(OPTIONAL)
                && value_names.contains(DEFAULTING),
        };
        self.settings
            .declared
            .push((self.path.to_string(), declaration));
    }
}

impl CrateSettings {
    /// The names listed, with every name a listed constant or static names, as far as such names reach.
    fn every_listed(&self) -> BTreeSet<String> {
        let mut listed = self.listed.clone();
        loop {
            let reached: BTreeSet<String> = listed
                .iter()
                .filter_map(|name| self.values.get(name))
                .flatten()
                .filter(|name| !listed.contains(*name))
                .cloned()
                .collect();
            if reached.is_empty() {
                return listed;
            }
            listed.extend(reached);
        }
    }

    /// Each declaration unlisted or optional with a default, as `path:line: name what`, an optional one with a default
    /// that waits for the user's yes put among those waiting instead.
    fn faults(&self, waiting: &mut BTreeSet<(String, String)>) -> Vec<String> {
        let listed = self.every_listed();
        let mut faults = Vec::new();
        for (path, declaration) in &self.declared {
            let DeclaredStatic { name, line, .. } = declaration;
            if !listed.contains(name) {
                faults.push(format!("{path}:{line}: {name} {UNLISTED}"));
            }
            if !declaration.is_optional_with_default {
                continue;
            }
            if OPTIONAL_WITH_DEFAULT_WAITING.contains(&(path.as_str(), name.as_str())) {
                waiting.insert((path.clone(), name.clone()));
            } else {
                faults.push(format!("{path}:{line}: {name} {OPTIONAL_WITH_DEFAULT}"));
            }
        }
        faults
    }
}

/// The crate a file is of: its path up to where the crate's own source starts; one crate for files outside any.
fn crate_of(path: &str) -> &str {
    path.rfind(CRATE_SOURCE).map_or("", |start| &path[..start])
}

/// Report every declared setting no object of its crate lists, and every optional one naming a default; fail where
/// there is one or a file cannot be read.
pub fn run(arguments: &[String], report: &mut Vec<String>) -> ExitCode {
    let files = program_files(arguments);
    let (trees, reading) = read_trees(&files);
    let mut crates: BTreeMap<&str, CrateSettings> = BTreeMap::new();
    for (path, tree) in &trees {
        let settings = crates.entry(crate_of(path)).or_default();
        SettingsReader { path, settings }.visit_file(tree);
    }
    let mut waiting = BTreeSet::new();
    for settings in crates.values() {
        report.extend(settings.faults(&mut waiting));
    }
    let no_longer = OPTIONAL_WITH_DEFAULT_WAITING
        .iter()
        .filter(|(path, name)| !waiting.contains(&(path.to_string(), name.to_string())));
    for (path, name) in no_longer.filter(|_| arguments.is_empty()) {
        report.push(format!("{path}: {name} {NO_LONGER_FOUND}"));
    }
    exit_code(report, reading)
}
