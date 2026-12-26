// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The check of the forms of Rust the code never writes: a macro of its own, a function named as a getter with `get_`,
//! `unsafe` outside the files that call the system, the sampler or a hosted plugin (.claude/core/CODE.md, "The code"),
//! and a number written as text (.claude/core/CODE.md, "Shape and names"). A number written as text is read as text
//! where it is what a person types (an argument of a call that presses keys or types), where it is a whole number
//! among the other words of a list, such as a saved rational among fractions or a name among names, and in the files
//! that read or write numbers as text.
//!
//! Run with no arguments, it reads every Rust file of `src/` and `development/`, tests included; with files named, each
//! of them. It prints each place that writes such a form, and fails where it prints any.

use std::process::ExitCode;

use proc_macro2::{Span, TokenStream, TokenTree};
use syn::punctuated::Punctuated;
use syn::token::Comma;
use syn::visit::Visit;
use syn::{
    Attribute, Expr, ExprArray, ExprCall, ExprLit, ExprMethodCall, ExprUnsafe, ItemConst, ItemImpl,
    ItemMacro, ItemTrait, Lit, LitStr, Macro, Signature, StmtMacro, TypeBareFn,
};

use crate::macro_arguments::{parse_macro, MacroArguments};
use crate::number_texts::{is_number_text, is_whole_text};
use crate::{every_rust_file, exit_code, read_trees, rust_names, BUILT, RUST_SUFFIX, SAMPLES};

/// The files that call the operating system's, the sampler's or a hosted plugin's functions, and the memory shared
/// with a plugin's process, the only ones that write `unsafe` (3986 A).
const CALLS_THE_SYSTEM: [&str; 11] = [
    "src/backend/src/audio/clock.rs",
    "src/backend/src/engine/workers.rs",
    "src/backend/src/fluid/mod.rs",
    "src/ux/tauri/src/platform.rs",
    "src/plugin_host/src/hosting/module.rs",
    "src/plugin_host/src/hosting/plugin.rs",
    "src/plugin_host/src/hosting/host_interfaces.rs",
    "src/plugin_host/src/hosting/processing.rs",
    "src/plugin_host/src/hosting/window.rs",
    "src/plugin_host/src/shared_block.rs",
    "src/tests/test_plugins/src/plugin.rs",
];
/// The files that read or write numbers as text, the only ones that write a number as text outside what a person
/// types, and the reason each does: the set file's readers and writers of numbers, the readers of what a person types
/// and of the program's start options, the writers of formats this project does not control (the Live set, the
/// circuit board's picture), the named-values check's own number tokens, and the chord-name table, whose names are
/// degrees of the scale (4452).
const WRITES_NUMBER_TEXT: [&str; 24] = [
    // The number tokens the named-values check passes, as syn writes them.
    "development/checks/src/named_values.rs",
    // Python's way of writing a number, and of reading a rational.
    "src/math/src/number.rs",
    "src/math/src/rational.rs",
    // The shortest text of a float a template fills in.
    "src/strings/src/template.rs",
    // The set file's own reader and writer of YAML.
    "src/model/src/file/data/loading.rs",
    "src/model/src/file/data/written.rs",
    "src/model/src/file/writing.rs",
    // A typed decimal, a typed grouping, a typed value of each kind, a list's typed places, and typed texts refused.
    "src/ux/src/window/tests/typed_texts.rs",
    "src/model/src/kinds/exact.rs",
    "src/model/src/values/grouping.rs",
    "src/core/src/editing/typed.rs",
    "src/core/src/editing/kinds/optional_list.rs",
    // The digits a one-row editor has typed so far.
    "src/model/src/pages/own_editors.rs",
    // A name's trailing number, as a copy's name counts on.
    "src/model/src/objects/naming.rs",
    // The digits Speech says as words.
    "src/synthesis/src/synth/oscillators/speech/tests.rs",
    // The program's start options and the helper's arguments, as a person types them.
    "src/ux/src/window/start_request.rs",
    "development/helper/src/headroom.rs",
    // The Live set's XML.
    "src/exporters/src/live.rs",
    "src/exporters/src/constants/live_xml.rs",
    // The circuit board picture's SVG.
    "development/helper/src/circuit_board/materials.rs",
    "development/helper/src/circuit_board/copper.rs",
    "development/helper/src/circuit_board/parts.rs",
    "development/helper/src/constants/board.rs",
    // The chord-name table: its shapes, bass notes and tensions are named by degrees of the scale (4452).
    "src/model/src/file/constants/file_format/chords.rs",
];
/// How the name of a chord's suffix ends, whose text is a chord's name, such as the 7 of G7 (4452).
const CHORD_SUFFIX_END: &str = "_CHORD_SUFFIX";
/// The words a call that presses keys or types starts with, whose texts are what a person types.
const TYPING_VERBS: [&str; 2] = [rust_names::PRESS, rust_names::TYPE];
/// How a getter's name would start.
const GETTER_START: &str = "get_";
/// What a report says of each form.
const DEFINES_A_MACRO: &str = "defines a macro: the code adds no macro of its own";
const NAMES_A_GETTER: &str = "names a function get_: a getter is a bare noun";
const WRITES_UNSAFE: &str =
    "writes unsafe outside the files that call the operating system, the sampler or a hosted plugin";
const WRITES_A_NUMBER_AS_TEXT: &str =
    "writes a number as text: store it as its number, and let its kind's one formatter show it";

/// The places of a file that write a form the code never writes, each by its line and what a report says of it.
struct FormFinder {
    may_write_unsafe: bool,
    may_write_number_text: bool,
    found: Vec<(usize, &'static str)>,
}

/// Whether a call presses keys or types, by the last word of its function's or method's name: its texts are what a
/// person types.
fn is_typing(name: &syn::Ident) -> bool {
    let name = name.to_string().to_lowercase();
    TYPING_VERBS.iter().any(|verb| name.starts_with(verb))
}

/// The text an expression is, where it is a text literal, or a reference to one.
fn text_literal(expression: &Expr) -> Option<&LitStr> {
    match expression {
        Expr::Lit(ExprLit {
            lit: Lit::Str(text),
            ..
        }) => Some(text),
        Expr::Reference(reference) => text_literal(&reference.expr),
        _ => None,
    }
}

/// Whether a list's items are words: one of its texts is no number, such as the `1/16` of `["1/16", "1"]`, a list of
/// saved rationals, or the `a; b` of a list of names.
fn is_list_of_words(items: &Punctuated<Expr, Comma>) -> bool {
    items
        .iter()
        .filter_map(text_literal)
        .any(|text| !is_number_text(&text.value()))
}

impl FormFinder {
    /// Put a place among those found.
    fn find(&mut self, span: Span, said: &'static str) {
        self.found.push((span.start().line, said));
    }

    /// Put a place that writes `unsafe` among those found, where the file may not.
    fn find_unsafe(&mut self, unsafety: Option<&syn::token::Unsafe>) {
        if let Some(unsafety) = unsafety {
            if !self.may_write_unsafe {
                self.find(unsafety.span, WRITES_UNSAFE);
            }
        }
    }

    /// Put a text among those found where it is a number written as text.
    fn look_at_text(&mut self, text: &LitStr) {
        if !self.may_write_number_text && is_number_text(&text.value()) {
            self.find(text.span(), WRITES_A_NUMBER_AS_TEXT);
        }
    }

    /// Put each text a macro's tokens write among those found where it is a number written as text, inside its
    /// brackets too.
    fn look_at_tokens(&mut self, tokens: TokenStream) {
        for token in tokens {
            match token {
                TokenTree::Group(group) => self.look_at_tokens(group.stream()),
                TokenTree::Literal(literal) => {
                    let written = TokenTree::Literal(literal).into();
                    if let Ok(text) = syn::parse2::<LitStr>(written) {
                        self.look_at_text(&text);
                    }
                }
                TokenTree::Ident(_) | TokenTree::Punct(_) => {}
            }
        }
    }

    /// Look at a call's arguments, passing over each text one that presses keys or types gives, which is what a person
    /// types.
    fn look_at_arguments(
        &mut self,
        name: Option<&syn::Ident>,
        arguments: &Punctuated<Expr, Comma>,
    ) {
        let typing = name.is_some_and(is_typing);
        for argument in arguments {
            if !(typing && text_literal(argument).is_some()) {
                self.visit_expr(argument);
            }
        }
    }

    /// Put a macro's call among those found where it defines a macro.
    fn look_at_macro(&mut self, called: &Macro) {
        if let Some(name) = called
            .path
            .get_ident()
            .filter(|name| *name == rust_names::MACRO_RULES)
        {
            self.find(name.span(), DEFINES_A_MACRO);
        }
    }
}

impl<'tree> Visit<'tree> for FormFinder {
    fn visit_lit_str(&mut self, text: &'tree LitStr) {
        self.look_at_text(text);
    }

    /// A function's call, whose texts are what a person types where it presses keys or types.
    fn visit_expr_call(&mut self, call: &'tree ExprCall) {
        let name = match &*call.func {
            Expr::Path(path) => path.path.segments.last().map(|segment| &segment.ident),
            _ => None,
        };
        self.visit_expr(&call.func);
        self.look_at_arguments(name, &call.args);
    }

    /// A method's call, whose texts are what a person types where it presses keys or types.
    fn visit_expr_method_call(&mut self, call: &'tree ExprMethodCall) {
        self.visit_expr(&call.receiver);
        self.look_at_arguments(Some(&call.method), &call.args);
    }

    /// A constant, whose text is a chord's name where it is a chord's suffix.
    fn visit_item_const(&mut self, item: &'tree ItemConst) {
        if !item.ident.to_string().ends_with(CHORD_SUFFIX_END) {
            syn::visit::visit_item_const(self, item);
        }
    }

    /// A list, whose whole numbers are words of it where another of its texts is no number.
    fn visit_expr_array(&mut self, list: &'tree ExprArray) {
        let words = is_list_of_words(&list.elems);
        for item in &list.elems {
            let is_whole = text_literal(item).is_some_and(|text| is_whole_text(&text.value()));
            if !(words && is_whole) {
                self.visit_expr(item);
            }
        }
    }

    /// Every macro's call, whose tokens syn does not read as expressions: read as the expressions they are where they
    /// parse as some, else token by token.
    fn visit_macro(&mut self, called: &'tree Macro) {
        match parse_macro(called) {
            Some(MacroArguments::Expressions(arguments)) => {
                for argument in &arguments {
                    self.visit_expr(argument);
                }
            }
            Some(MacroArguments::List(list)) => self.visit_expr(&list),
            Some(MacroArguments::Matches(parts)) => {
                self.visit_expr(&parts.0);
                self.visit_pat(&parts.1);
                parts.2.iter().for_each(|guard| self.visit_expr(guard));
            }
            None => self.look_at_tokens(called.tokens.clone()),
        }
        syn::visit::visit_macro(self, called);
    }

    /// Every attribute but a doc comment, whose text is prose.
    fn visit_attribute(&mut self, attribute: &'tree Attribute) {
        if !attribute.path().is_ident(rust_names::DOC) {
            syn::visit::visit_attribute(self, attribute);
        }
    }

    fn visit_item_macro(&mut self, item: &'tree ItemMacro) {
        self.look_at_macro(&item.mac);
        syn::visit::visit_item_macro(self, item);
    }

    fn visit_stmt_macro(&mut self, statement: &'tree StmtMacro) {
        self.look_at_macro(&statement.mac);
        syn::visit::visit_stmt_macro(self, statement);
    }

    /// Every function's signature, an item's, a method's and a trait's alike.
    fn visit_signature(&mut self, signature: &'tree Signature) {
        if signature.ident.to_string().starts_with(GETTER_START) {
            self.find(signature.ident.span(), NAMES_A_GETTER);
        }
        self.find_unsafe(signature.unsafety.as_ref());
        syn::visit::visit_signature(self, signature);
    }

    fn visit_expr_unsafe(&mut self, block: &'tree ExprUnsafe) {
        self.find_unsafe(Some(&block.unsafe_token));
        syn::visit::visit_expr_unsafe(self, block);
    }

    fn visit_item_impl(&mut self, item: &'tree ItemImpl) {
        self.find_unsafe(item.unsafety.as_ref());
        syn::visit::visit_item_impl(self, item);
    }

    fn visit_item_trait(&mut self, item: &'tree ItemTrait) {
        self.find_unsafe(item.unsafety.as_ref());
        syn::visit::visit_item_trait(self, item);
    }

    fn visit_type_bare_fn(&mut self, function: &'tree TypeBareFn) {
        self.find_unsafe(function.unsafety.as_ref());
        syn::visit::visit_type_bare_fn(self, function);
    }
}

/// Whether the check reads a file: a Rust file that is neither built nor a sample.
fn is_read(path: &str) -> bool {
    path.ends_with(RUST_SUFFIX) && !path.contains(BUILT) && !path.starts_with(SAMPLES)
}

/// Whether a file is one of those that call the system, and so may write `unsafe`.
fn is_calling_the_system(path: &str) -> bool {
    CALLS_THE_SYSTEM.iter().any(|caller| path.ends_with(caller))
}

/// Report every place a file writes a form the code never writes, and fail where there is one or a file cannot be
/// read.
pub fn run(arguments: &[String], report: &mut Vec<String>) -> ExitCode {
    let files: Vec<String> = if arguments.is_empty() {
        every_rust_file()
    } else {
        arguments.to_vec()
    };
    let read: Vec<String> = files.into_iter().filter(|path| is_read(path)).collect();
    let (trees, reading) = read_trees(&read);
    for (path, tree) in &trees {
        let mut finder = FormFinder {
            may_write_unsafe: is_calling_the_system(path),
            may_write_number_text: WRITES_NUMBER_TEXT
                .iter()
                .any(|writer| path.ends_with(writer)),
            found: Vec::new(),
        };
        finder.visit_file(tree);
        report.extend(
            finder
                .found
                .iter()
                .map(|(line, said)| format!("{path}:{line}: {said}")),
        );
    }
    exit_code(report, reading)
}
