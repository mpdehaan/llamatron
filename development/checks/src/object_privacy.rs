// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The check that an object's settings are reached only through their declarations (CLAUDE.md, "Objects"), in every
//! crate of `src/`: no object with settings offers a getter or setter of its own whose whole body reads or stores one
//! setting, and no code outside the settings library reaches a setting by its word in the file, through the store's
//! value under a word, a change of a value in place, or a declaration's word.
//!
//! Run with no arguments, it reads every Rust file of `src/` but the tests, and reports each file it lists as still
//! reaching settings by word that no longer does; with files named, each of them. It prints each place it finds, and
//! fails where it prints any.

use std::collections::BTreeSet;
use std::process::ExitCode;

use syn::punctuated::Punctuated;
use syn::visit::Visit;
use syn::{
    Expr, ExprMethodCall, ImplItem, ImplItemFn, ItemFn, ItemImpl, ItemMod, Macro, Stmt, Token,
    Type, Visibility,
};

use crate::{exit_code, is_test_only, program_files, read_trees, rust_names};

/// The trait of an object holding its settings in a store, and the store's field and the methods that give it.
const HAS_SETTINGS: &str = "HasSettings";
const STORE_FIELD: &str = rust_names::SETTINGS;
const STORE_METHODS: [&str; 2] = [rust_names::SETTINGS, rust_names::SETTINGS_MUT];
/// The three ways an object reaches one setting through its declaration.
const SETTING_METHODS: [&str; 3] = [rust_names::GET, rust_names::OWN, rust_names::SET];
/// The store's value under a word, and its change of a value in place, by their names and counts of arguments; and a
/// declaration's word.
const HELD: (&str, usize) = (rust_names::HELD, 1);
const CHANGE: (&str, usize) = (rust_names::CHANGE, 2);
const WORD: &str = rust_names::NAME;
/// A setting's id, whose word a declaration's id also gives.
const ID: &str = rust_names::ID;
/// The settings library, whose own code reaches a setting's value by its word for every object.
const SETTINGS_LIBRARY: &str = "src/core/src/editing/";
/// What a report says.
const NAMED_ACCESSOR: &str =
    "a getter or setter of its own only reads or stores one setting: reach it through its declaration";
const BY_WORD: &str =
    "a setting is reached by its word in the file: reach it through its declaration";
const NO_LONGER_FOUND: &str =
    "is listed as still doing so but no longer does: take it off the list";
/// The files that still reach a setting other than through its declaration, each with what it does: mostly an
/// object's own file reading, writing or renaming its data around its store, and code that builds or compares an
/// object's data by its words. Each waits for the user's yes to stay or to move onto its object's declarations.
const UNMOVED: [(&str, &str); 16] = [
    ("src/model/src/kinds/checked.rs", BY_WORD),
    ("src/model/src/objects/clip/mod.rs", BY_WORD),
    ("src/model/src/objects/generators/mod.rs", BY_WORD),
    ("src/model/src/objects/instrument.rs", BY_WORD),
    ("src/model/src/objects/pattern.rs", BY_WORD),
    ("src/model/src/objects/pattern.rs", NAMED_ACCESSOR),
    ("src/model/src/objects/scene/mod.rs", BY_WORD),
    ("src/model/src/objects/setlist/mod.rs", BY_WORD),
    ("src/model/src/objects/song/mod.rs", BY_WORD),
    ("src/model/src/objects/track/mod.rs", BY_WORD),
    ("src/song_writing/src/choices/member.rs", BY_WORD),
    (
        "src/synthesis/src/synth/oscillators/basic/settings.rs",
        BY_WORD,
    ),
    (
        "src/synthesis/src/synth/oscillators/kit/settings.rs",
        BY_WORD,
    ),
    ("src/synthesis/src/synth/sound/block.rs", BY_WORD),
    ("src/synthesis/src/synth/sound/mod.rs", BY_WORD),
    ("src/tracker/src/document/history.rs", BY_WORD),
];

/// The places a file reaches a setting other than through its declaration, by line.
struct SettingReach<'a> {
    with_settings: &'a BTreeSet<String>,
    is_library: bool,
    found: Vec<(usize, &'static str)>,
}

/// The name of a type as an impl block names it, its path's last part.
fn type_name(written: &Type) -> Option<String> {
    let Type::Path(path) = written else {
        return None;
    };
    path.path
        .segments
        .last()
        .map(|segment| segment.ident.to_string())
}

/// Whether an expression is the object or its store: `self`, `self.settings`, `self.settings()`.
fn is_object_or_store(receiver: &Expr) -> bool {
    match receiver {
        Expr::Path(path) => path.path.is_ident(rust_names::SELF),
        Expr::Field(field) => is_store(receiver) && is_object_or_store(&field.base),
        Expr::MethodCall(call) => is_store(receiver) && is_object_or_store(&call.receiver),
        _ => false,
    }
}

/// Whether an expression names a store of settings: a field or a local named for it, or a method that gives it.
fn is_store(receiver: &Expr) -> bool {
    match receiver {
        Expr::Field(field) => {
            matches!(&field.member, syn::Member::Named(name) if name == STORE_FIELD)
        }
        Expr::Path(path) => path.path.is_ident(STORE_FIELD),
        Expr::MethodCall(call) => STORE_METHODS.iter().any(|method| call.method == method),
        _ => false,
    }
}

/// Whether a function's whole body reads or stores one setting through its declaration.
fn only_reaches_one_setting(function: &ImplItemFn) -> bool {
    let [Stmt::Expr(Expr::MethodCall(call), None)] = function.block.stmts.as_slice() else {
        return false;
    };
    let reaches = SETTING_METHODS.iter().any(|method| call.method == method);
    let declared = matches!(call.args.first(), Some(Expr::Reference(_)));
    reaches && declared && is_object_or_store(&call.receiver)
}

/// Whether a name is a constant's or a static's, written in capitals.
fn is_constant_name(name: &str) -> bool {
    name.chars().any(|character| character.is_ascii_uppercase())
        && name.chars().all(|character| {
            character.is_ascii_uppercase() || character.is_ascii_digit() || character == '_'
        })
}

/// Whether an expression is a declared setting, or its id: a static named in capitals, as `GROOVE` or
/// `scene::GROOVE.id()`.
fn is_declaration(receiver: &Expr) -> bool {
    match receiver {
        Expr::Path(path) => path
            .path
            .segments
            .last()
            .is_some_and(|segment| is_constant_name(&segment.ident.to_string())),
        Expr::MethodCall(call) => {
            call.method == ID && call.args.is_empty() && is_declaration(&call.receiver)
        }
        _ => false,
    }
}

/// Whether a method call reaches a setting by its word.
fn is_by_word(call: &ExprMethodCall) -> bool {
    let arguments = call.args.len();
    let is_store_call = [HELD, CHANGE]
        .iter()
        .any(|(name, count)| call.method == name && arguments == *count);
    let is_word = call.method == WORD && arguments == 0 && is_declaration(&call.receiver);
    (is_store_call && is_store(&call.receiver)) || is_word
}

impl<'tree> Visit<'tree> for SettingReach<'_> {
    fn visit_item_mod(&mut self, module: &'tree ItemMod) {
        if !is_test_only(&module.attrs) {
            syn::visit::visit_item_mod(self, module);
        }
    }

    /// A test, which may build its data by words, as in a file of tests its crate compiles only for them.
    fn visit_item_fn(&mut self, function: &'tree ItemFn) {
        let is_test = function
            .attrs
            .iter()
            .any(|attribute| attribute.path().is_ident(rust_names::TEST));
        if !is_test {
            syn::visit::visit_item_fn(self, function);
        }
    }

    fn visit_item_impl(&mut self, implemented: &'tree ItemImpl) {
        let holds_settings =
            type_name(&implemented.self_ty).is_some_and(|name| self.with_settings.contains(&name));
        if implemented.trait_.is_none() && holds_settings {
            for item in &implemented.items {
                let ImplItem::Fn(function) = item else {
                    continue;
                };
                let is_offered = !matches!(function.vis, Visibility::Inherited);
                if is_offered && only_reaches_one_setting(function) {
                    self.found
                        .push((function.sig.ident.span().start().line, NAMED_ACCESSOR));
                }
            }
        }
        syn::visit::visit_item_impl(self, implemented);
    }

    /// A list's items, which a macro's tokens hide from the walk, are read as the expressions they are.
    fn visit_macro(&mut self, called: &'tree Macro) {
        if !called.path.is_ident(rust_names::VEC) {
            return;
        }
        let Ok(items) = called.parse_body_with(Punctuated::<Expr, Token![,]>::parse_terminated)
        else {
            return;
        };
        for item in &items {
            self.visit_expr(item);
        }
    }

    fn visit_expr_method_call(&mut self, call: &'tree ExprMethodCall) {
        if !self.is_library && is_by_word(call) {
            self.found.push((call.method.span().start().line, BY_WORD));
        }
        syn::visit::visit_expr_method_call(self, call);
    }
}

/// The types with settings a file's impl blocks name: each type that implements the trait of an object with settings.
fn types_with_settings(tree: &syn::File) -> Vec<String> {
    let mut names = Vec::new();
    for item in &tree.items {
        let syn::Item::Impl(implemented) = item else {
            continue;
        };
        let implements = implemented
            .trait_
            .as_ref()
            .and_then(|(_, path, _)| path.segments.last())
            .is_some_and(|segment| segment.ident == HAS_SETTINGS);
        if implements {
            names.extend(type_name(&implemented.self_ty));
        }
    }
    names
}

/// Report every place a setting is reached other than through its declaration, and every file listed as still doing so
/// that no longer does; fail where there is one or a file cannot be read.
pub fn run(arguments: &[String], report: &mut Vec<String>) -> ExitCode {
    let files = program_files(arguments);
    let (trees, reading) = read_trees(&files);
    let with_settings: BTreeSet<String> = trees
        .iter()
        .flat_map(|(_, tree)| types_with_settings(tree))
        .collect();
    let mut unmoved = BTreeSet::new();
    for (path, tree) in &trees {
        for (line, why) in places_of(path, tree, &with_settings) {
            if UNMOVED.contains(&(path, why)) {
                unmoved.insert((*path, why));
            } else {
                report.push(format!("{path}:{line}: {why}"));
            }
        }
    }
    let no_longer = UNMOVED.iter().filter(|listed| !unmoved.contains(*listed));
    for (path, why) in no_longer.filter(|_| arguments.is_empty()) {
        report.push(format!("{path}: {why}: {NO_LONGER_FOUND}"));
    }
    exit_code(report, reading)
}

/// Each place a file reaches a setting other than through its declaration, by line, once a line.
fn places_of(
    path: &str,
    tree: &syn::File,
    with_settings: &BTreeSet<String>,
) -> Vec<(usize, &'static str)> {
    let mut reach = SettingReach {
        with_settings,
        is_library: path.contains(SETTINGS_LIBRARY),
        found: Vec::new(),
    };
    reach.visit_file(tree);
    reach.found.sort_unstable();
    // A line reaching one setting by its word twice over, as `settings.held(LEVEL.name())`, is reported once.
    reach.found.dedup();
    reach.found
}
