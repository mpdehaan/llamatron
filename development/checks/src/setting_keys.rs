// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The check that every declared setting is listed by an object (.claude/core/CODE.md, "Objects and settings"): each
//! static declaring a setting, a ramp's settings or a shape's is named by code of its own crate that builds an object's
//! entries or layout, directly or through a constant or static that code names, since a setting no object lists is one
//! nothing reads or writes. A name means the declaration of the file it is written in where that file declares it, else
//! that of the module the file imports it from, so that a part's own setting is not taken for another part's of the
//! same name. An optional setting, which plays nothing of its own when left out, names no default.
//!
//! Run with no arguments, it reads every Rust file of `src/` but the tests, each crate on its own; with files named,
//! those files together, as one crate. It prints each declaration it finds unlisted or optional with a default, and
//! fails where it prints any.

use std::collections::{BTreeMap, BTreeSet};
use std::process::ExitCode;

use proc_macro2::TokenStream;
use quote::ToTokens;
use syn::visit::Visit;
use syn::{ImplItemConst, ImplItemFn, ItemConst, ItemFn, ItemMod, ItemStatic, ItemUse, Type};

use crate::mentions::{imported, is_module_file, mentions_in, Mention, NameReach};
use crate::{exit_code, is_test_only, program_files, read_trees, rust_names};

/// The types of a static that declares settings: one setting, a ramp's three and a shape's four.
const DECLARATION_TYPES: [&str; 3] = ["Setting", "RampSettings", "ShapeSettings"];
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

/// A constant or static by its file and its name.
type ValueKey = (String, String);

/// A static declaring settings: its file and name, its line, and whether it is optional and names a default.
struct DeclaredStatic {
    key: ValueKey,
    line: usize,
    is_optional_with_default: bool,
}

/// What a crate's files declare and list.
#[derive(Default)]
struct CrateSettings {
    declared: Vec<DeclaredStatic>,
    /// The names code that lists settings holds, each with its file.
    listed: Vec<(String, Mention)>,
    /// Each constant and static, with the names its value holds.
    values: BTreeMap<ValueKey, Vec<Mention>>,
    /// The module each file imports a name from, by the name.
    imports: BTreeMap<String, BTreeMap<String, String>>,
}

/// Every name a stream of tokens holds, at any depth.
fn names_in(tokens: TokenStream) -> Vec<Mention> {
    let mut names = Vec::new();
    mentions_in(tokens, &mut names);
    names
}

/// Whether some names hold one.
fn holds_name(names: &[Mention], name: &str) -> bool {
    names.iter().any(|held| held.name == name)
}

/// The reader of one file into its crate's settings.
struct SettingsReader<'a> {
    path: &'a str,
    settings: &'a mut CrateSettings,
}

impl SettingsReader<'_> {
    /// Put a function's names among those listed, where it builds an object's entries or layout.
    fn read_function(&mut self, tokens: TokenStream) {
        let names = names_in(tokens);
        if LISTING_TYPES
            .iter()
            .any(|listing| holds_name(&names, listing))
        {
            let of_file = names.into_iter().map(|name| (self.path.to_string(), name));
            self.settings.listed.extend(of_file);
        }
    }

    /// Note a constant or static with the names its value holds.
    fn read_value(&mut self, name: String, value: TokenStream) {
        let key = (self.path.to_string(), name);
        let names = names_in(value);
        self.settings.values.entry(key).or_default().extend(names);
    }
}

impl<'tree> Visit<'tree> for SettingsReader<'_> {
    fn visit_item_mod(&mut self, module: &'tree ItemMod) {
        if !is_test_only(&module.attrs) {
            syn::visit::visit_item_mod(self, module);
        }
    }

    fn visit_item_use(&mut self, used: &'tree ItemUse) {
        let names = self.settings.imports.entry(self.path.to_string());
        imported(&used.tree, None, names.or_default());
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
        let value_names = names_in(declared.expr.to_token_stream());
        self.settings.declared.push(DeclaredStatic {
            key: (self.path.to_string(), name),
            line: declared.ident.span().start().line,
            is_optional_with_default: holds_name(&value_names, OPTIONAL)
                && holds_name(&value_names, DEFAULTING),
        });
    }
}

impl CrateSettings {
    /// The constants and statics a name in a file means: the file's own where it is written plainly and the file has
    /// one, else those of the module it is imported from or written after, else every one of the name.
    fn meant(&self, path: &str, mention: &Mention) -> Vec<&ValueKey> {
        let named: Vec<&ValueKey> = self
            .values
            .keys()
            .filter(|(_, name)| *name == mention.name)
            .collect();
        let is_own = |key: &&ValueKey| key.0 == path;
        let module = match &mention.reach {
            NameReach::Plain if named.iter().any(is_own) => {
                return named.into_iter().filter(is_own).collect();
            }
            NameReach::Plain => self
                .imports
                .get(path)
                .and_then(|names| names.get(&mention.name)),
            NameReach::Path(module) => module.as_ref(),
            NameReach::Method => None,
        };
        let is_of_module =
            |key: &&ValueKey| module.is_some_and(|module| is_module_file(&key.0, module));
        let of_module: Vec<&ValueKey> = named.iter().copied().filter(is_of_module).collect();
        if of_module.is_empty() {
            named
        } else {
            of_module
        }
    }

    /// The constants and statics listed, with every one that a listed one names, as far as such names reach.
    fn every_listed(&self) -> BTreeSet<&ValueKey> {
        let mut listed = BTreeSet::new();
        let mut waiting: Vec<&ValueKey> = self
            .listed
            .iter()
            .flat_map(|(path, name)| self.meant(path, name))
            .collect();
        while let Some(key) = waiting.pop() {
            if listed.insert(key) {
                let names = self.values.get(key).into_iter().flatten();
                waiting.extend(names.flat_map(|name| self.meant(&key.0, name)));
            }
        }
        listed
    }

    /// Each declaration unlisted or optional with a default, as `path:line: name what`.
    fn faults(&self) -> Vec<String> {
        let listed = self.every_listed();
        let mut faults = Vec::new();
        for declaration in &self.declared {
            let DeclaredStatic { key, line, .. } = declaration;
            let (path, name) = key;
            if !listed.contains(key) {
                faults.push(format!("{path}:{line}: {name} {UNLISTED}"));
            }
            if declaration.is_optional_with_default {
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
    for settings in crates.values() {
        report.extend(settings.faults());
    }
    exit_code(report, reading)
}
