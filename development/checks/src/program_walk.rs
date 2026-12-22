// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The walk over the program's code outside its tests that hands a check each function, match, chain of calls and
//! closure with where it stands, a macro's tokens read as the expressions they hold.

use std::collections::{BTreeMap, BTreeSet};
use std::process::ExitCode;

use proc_macro2::Span;
use syn::spanned::Spanned;
use syn::visit::{self, Visit};
use syn::{
    Block, Expr, ExprClosure, ExprLet, ExprMatch, ExprMethodCall, ImplItemConst, ImplItemFn, Item,
    ItemConst, ItemEnum, ItemFn, ItemImpl, ItemStatic, ItemTrait, Local, LocalInit, Macro, Pat,
    ReturnType, Signature, TraitItemConst, TraitItemFn,
};

use crate::chains::calls_in_order;
use crate::macro_arguments::{parse_macro, MacroArguments};
use crate::test_modules::TestModules;
use crate::unused_items::SELF_TYPE;
use crate::{
    exit_code, is_testing_item, item_attributes, last_name, program_files, read_trees, rust_names,
    type_name, SourceReading,
};

/// An enum the program defines: the file that does, and its cases.
pub(crate) struct DefinedEnum {
    pub(crate) path: String,
    pub(crate) cases: BTreeSet<String>,
}

/// The names the program's code defines, by which a check tells its own things from the libraries'.
#[derive(Default)]
pub(crate) struct ProgramNames {
    enums: BTreeMap<String, DefinedEnum>,
    methods: BTreeSet<String>,
    /// The methods that give back the value they are called on, changed.
    modifiers: BTreeSet<String>,
    traits: BTreeSet<String>,
}

impl ProgramNames {
    /// The names some files define.
    fn from_files(trees: &[(&str, syn::File)]) -> ProgramNames {
        let mut names = ProgramNames::default();
        for (path, tree) in trees {
            let mut finder = NameFinder {
                path,
                names: &mut names,
                owner: None,
            };
            finder.visit_file(tree);
        }
        names
    }

    /// An enum by its name, where the program defines it.
    pub(crate) fn defined_enum(&self, name: &str) -> Option<&DefinedEnum> {
        self.enums.get(name)
    }

    /// Whether a method's name is one the program defines a method by, and no standard method's.
    pub(crate) fn is_own_method(&self, name: &str) -> bool {
        self.methods.contains(name) && !rust_names::STANDARD_METHODS.contains(&name)
    }

    /// Whether a method of a name takes its value whole and gives one of the same type back.
    pub(crate) fn is_modifier(&self, name: &str) -> bool {
        self.modifiers.contains(name)
    }

    pub(crate) fn has_trait(&self, name: &str) -> bool {
        self.traits.contains(name)
    }
}

/// The names one file defines, added to the program's.
struct NameFinder<'names> {
    path: &'names str,
    names: &'names mut ProgramNames,
    /// The type of the impl block being read.
    owner: Option<String>,
}

impl<'tree> Visit<'tree> for NameFinder<'_> {
    fn visit_item(&mut self, item: &'tree Item) {
        if !is_testing_item(item_attributes(item)) {
            visit::visit_item(self, item);
        }
    }

    fn visit_item_enum(&mut self, item: &'tree ItemEnum) {
        let cases = item.variants.iter().map(|case| case.ident.to_string());
        let defined = DefinedEnum {
            path: self.path.to_string(),
            cases: cases.collect(),
        };
        self.names.enums.insert(item.ident.to_string(), defined);
    }

    fn visit_impl_item_fn(&mut self, method: &'tree ImplItemFn) {
        if !is_testing_item(&method.attrs) {
            visit::visit_impl_item_fn(self, method);
        }
    }

    fn visit_item_trait(&mut self, item: &'tree ItemTrait) {
        self.names.traits.insert(item.ident.to_string());
        visit::visit_item_trait(self, item);
    }

    fn visit_item_impl(&mut self, block: &'tree ItemImpl) {
        self.owner = type_name(&block.self_ty);
        visit::visit_item_impl(self, block);
        self.owner = None;
    }

    fn visit_signature(&mut self, signature: &'tree Signature) {
        let Some(receiver) = signature.receiver() else {
            return;
        };
        let name = signature.ident.to_string();
        let is_whole = receiver.reference.is_none();
        if is_whole && gives_its_type(&signature.output, self.owner.as_deref()) {
            self.names.modifiers.insert(name.clone());
        }
        self.names.methods.insert(name);
    }
}

/// Whether a method gives back a value of its own type, written `Self` or by the type's name.
fn gives_its_type(output: &ReturnType, owner: Option<&str>) -> bool {
    let ReturnType::Type(_, given) = output else {
        return false;
    };
    let given = type_name(given);
    given.is_some_and(|given| given == SELF_TYPE || Some(given.as_str()) == owner)
}

/// Where a piece of code stands: its file, the type whose impl block holds it and the trait that block implements,
/// where one does, and whether it is a constant's or a static's value.
#[derive(Clone)]
pub(crate) struct CodeContext<'path> {
    pub(crate) path: &'path str,
    pub(crate) owner: Option<String>,
    pub(crate) implemented: Option<String>,
    pub(crate) in_constant: bool,
}

impl<'path> CodeContext<'path> {
    /// Code of a file that stands in no impl block and no constant.
    fn new(path: &'path str) -> CodeContext<'path> {
        CodeContext {
            path,
            owner: None,
            implemented: None,
            in_constant: false,
        }
    }
}

/// A `match`, or a `matches!` or a `let` of a pattern that may fail as the match it stands for: where it starts, each
/// arm's pattern, and whether an arm has a guard.
pub(crate) struct MatchCode<'code> {
    pub(crate) start: Span,
    pub(crate) patterns: Vec<&'code Pat>,
    pub(crate) has_guard: bool,
}

/// What a check does with each kind of code the walk meets; a check reads only the kinds it writes a method for.
pub(crate) trait CodeReader {
    /// A function, a method or a trait's method, its body none where a trait only declares it.
    fn read_function(
        &mut self,
        _context: &CodeContext<'_>,
        _signature: &Signature,
        _body: Option<&Block>,
    ) {
    }

    fn read_match(&mut self, _context: &CodeContext<'_>, _matched: &MatchCode<'_>) {}

    /// A whole chain of method calls, by its last call.
    fn read_chain(&mut self, _context: &CodeContext<'_>, _last: &ExprMethodCall) {}

    fn read_closure(&mut self, _context: &CodeContext<'_>, _closure: &ExprClosure) {}
}

/// One file's walk, handing the code it meets to a check.
struct ProgramWalk<'walk, R> {
    context: CodeContext<'walk>,
    reader: &'walk mut R,
}

impl<'walk, R: CodeReader> ProgramWalk<'walk, R> {
    /// Read code with where it stands, and go back to where the code around it stands.
    fn read_inside(&mut self, inside: CodeContext<'walk>, read: impl FnOnce(&mut Self)) {
        let outer = std::mem::replace(&mut self.context, inside);
        read(self);
        self.context = outer;
    }

    /// Read a function or a trait, which stands in no impl block.
    fn read_unowned(&mut self, read: impl FnOnce(&mut Self)) {
        self.read_inside(CodeContext::new(self.context.path), read);
    }

    /// Read a constant's or a static's value.
    fn read_constant(&mut self, value: &Expr) {
        let inside = CodeContext {
            in_constant: true,
            ..self.context.clone()
        };
        self.read_inside(inside, |walk| walk.visit_expr(value));
    }

    /// Hand over a pattern written alone, with its guard, as the match it stands for: its cases, and every other.
    fn read_lone_pattern(&mut self, start: Span, pattern: &Pat, guard: Option<&Expr>) {
        let every_other = every_other_case();
        let code = MatchCode {
            start,
            patterns: vec![pattern, &every_other],
            has_guard: guard.is_some(),
        };
        self.reader.read_match(&self.context, &code);
    }
}

impl<'tree, R: CodeReader> Visit<'tree> for ProgramWalk<'_, R> {
    fn visit_item(&mut self, item: &'tree Item) {
        if !is_testing_item(item_attributes(item)) {
            visit::visit_item(self, item);
        }
    }

    fn visit_item_impl(&mut self, block: &'tree ItemImpl) {
        let owner = type_name(&block.self_ty);
        let implemented = block.trait_.as_ref();
        let inside = CodeContext {
            owner,
            implemented: implemented.and_then(|(_, path, _)| last_name(path)),
            ..CodeContext::new(self.context.path)
        };
        self.read_inside(inside, |walk| visit::visit_item_impl(walk, block));
    }

    fn visit_item_trait(&mut self, declared: &'tree ItemTrait) {
        self.read_unowned(|walk| visit::visit_item_trait(walk, declared));
    }

    fn visit_item_fn(&mut self, function: &'tree ItemFn) {
        self.read_unowned(|walk| {
            let (signature, body) = (&function.sig, Some(&*function.block));
            walk.reader.read_function(&walk.context, signature, body);
            visit::visit_item_fn(walk, function);
        });
    }

    fn visit_impl_item_fn(&mut self, method: &'tree ImplItemFn) {
        if !is_testing_item(&method.attrs) {
            self.reader
                .read_function(&self.context, &method.sig, Some(&method.block));
            visit::visit_impl_item_fn(self, method);
        }
    }

    fn visit_trait_item_fn(&mut self, method: &'tree TraitItemFn) {
        self.reader
            .read_function(&self.context, &method.sig, method.default.as_ref());
        visit::visit_trait_item_fn(self, method);
    }

    fn visit_item_const(&mut self, constant: &'tree ItemConst) {
        self.read_constant(&constant.expr);
    }

    fn visit_item_static(&mut self, constant: &'tree ItemStatic) {
        self.read_constant(&constant.expr);
    }

    fn visit_impl_item_const(&mut self, constant: &'tree ImplItemConst) {
        self.read_constant(&constant.expr);
    }

    fn visit_trait_item_const(&mut self, constant: &'tree TraitItemConst) {
        if let Some((_, value)) = &constant.default {
            self.read_constant(value);
        }
    }

    fn visit_expr_match(&mut self, matched: &'tree ExprMatch) {
        let code = MatchCode {
            start: matched.match_token.span,
            patterns: matched.arms.iter().map(|arm| &arm.pat).collect(),
            has_guard: matched.arms.iter().any(|arm| arm.guard.is_some()),
        };
        self.reader.read_match(&self.context, &code);
        visit::visit_expr_match(self, matched);
    }

    /// The pattern of an `if let` or a `while let`.
    fn visit_expr_let(&mut self, tried: &'tree ExprLet) {
        self.read_lone_pattern(tried.let_token.span, &tried.pat, None);
        visit::visit_expr_let(self, tried);
    }

    /// A `let` with an `else`, whose pattern may fail.
    fn visit_local(&mut self, local: &'tree Local) {
        let may_fail = |init: &LocalInit| init.diverge.is_some();
        if local.init.as_ref().is_some_and(may_fail) {
            self.read_lone_pattern(local.let_token.span, &local.pat, None);
        }
        visit::visit_local(self, local);
    }

    fn visit_macro(&mut self, called: &'tree Macro) {
        match parse_macro(called) {
            Some(MacroArguments::Matches(parts)) => {
                let (value, pattern, guard) = *parts;
                self.read_lone_pattern(called.path.span(), &pattern, guard.as_ref());
                self.visit_expr(&value);
                if let Some(guard) = guard {
                    self.visit_expr(&guard);
                }
            }
            Some(MacroArguments::List(list)) => self.visit_expr(&list),
            Some(MacroArguments::Expressions(arguments)) => {
                for argument in &arguments {
                    self.visit_expr(argument);
                }
            }
            None => {}
        }
    }

    /// A chain is handed over once, whole; then what it starts from and each call's arguments are read.
    fn visit_expr_method_call(&mut self, last: &'tree ExprMethodCall) {
        self.reader.read_chain(&self.context, last);
        let calls = calls_in_order(last);
        if let Some(first) = calls.first() {
            self.visit_expr(&first.receiver);
        }
        for argument in calls.iter().flat_map(|call| &call.args) {
            self.visit_expr(argument);
        }
    }

    /// A closure is working code, in a constant's or a static's value too.
    fn visit_expr_closure(&mut self, closure: &'tree ExprClosure) {
        self.reader.read_closure(&self.context, closure);
        let inside = CodeContext {
            in_constant: false,
            ..self.context.clone()
        };
        self.read_inside(inside, |walk| visit::visit_expr_closure(walk, closure));
    }
}

/// The pattern `_`, which takes every case a `matches!` does not name.
fn every_other_case() -> Pat {
    Pat::Wild(syn::PatWild {
        attrs: Vec::new(),
        underscore_token: syn::token::Underscore::default(),
    })
}

/// Walk every file of the program, and any other file named, in the order of their paths, with the check made from the
/// names they define; and say whether every file could be read. A file built only for the tests is not walked, and
/// defines no name.
pub(crate) fn walk_program<R: CodeReader>(
    arguments: &[String],
    new_reader: impl FnOnce(ProgramNames) -> R,
) -> (R, SourceReading) {
    let mut files = program_files(&[]);
    files.extend_from_slice(arguments);
    files.sort_unstable();
    files.dedup();
    let (mut trees, reading) = read_trees(&files);
    let test_modules = TestModules::from_files(&trees);
    trees.retain(|(path, _)| !test_modules.has_file(path));
    let mut reader = new_reader(ProgramNames::from_files(&trees));
    for (path, tree) in &trees {
        let mut walk = ProgramWalk {
            context: CodeContext::new(path),
            reader: &mut reader,
        };
        walk.visit_file(tree);
    }
    (reader, reading)
}

/// Whether a report asked about some files says what stands in a file: one of them, or any where none is named.
pub(crate) fn is_asked_about(arguments: &[String], path: &str) -> bool {
    arguments.is_empty() || arguments.iter().any(|named| named == path)
}

/// How a check in report mode ends: failed where a file could not be read, and clean whatever it printed.
pub(crate) fn report_mode_exit_code(reading: SourceReading) -> ExitCode {
    exit_code(&[], reading)
}
