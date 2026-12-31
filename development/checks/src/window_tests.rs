// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The check that a test of the window acts only as a person can and finds each thing by its words, through the tests'
//! reader (.claude/rules/TESTING.md, "The kinds of test"). In the tests of `src/ux/src` and in the walks of the real
//! page it reports each place that reads a field, the lights or the page's address of the window, writes a place or a
//! target by hand, names an arrow key without saying where it lands, outside the one test of the arrows on every page,
//! sends an input that the test built, or defines a helper that presses keys or clicks on a window without the reader.
//!
//! Run with no arguments, it reads every such file; with files named, each of them. It prints each place, then the
//! number of tests, of assertions and of places of each file, then of all. It reports, and fails nothing.

use std::collections::BTreeSet;
use std::process::ExitCode;

use proc_macro2::Span;
use syn::spanned::Spanned;
use syn::visit::{self, Visit};
use syn::{
    Expr, ExprCall, ExprField, ExprMethodCall, FnArg, ItemFn, Macro, Member, PatTupleStruct, Path,
    Type,
};

use crate::macro_arguments::{macro_name, parse_macro, MacroArguments};
use crate::program_walk::report_mode_exit_code;
use crate::{
    every_rust_file, is_test_file, last_name, read_trees, rust_names, type_name, RUST_SUFFIX,
};

/// The folder of the window's code, whose files of tests are read; the folder in it of the reader, which finds the
/// things that the tests name; and the folder of the walks.
const WINDOW_FOLDER: &str = "src/ux/src/";
const READER_FOLDER: &str = "src/ux/src/testing/";
const WALKS_FOLDER: &str = "src/ux/tauri/tests/end_to_end/";
/// The reader's functions for a test of an arrow, whose first argument names it: each presses it once and says where it
/// must land.
const ARROW_METHODS: [&str; 2] = [rust_names::ARROW_TO, rust_names::ARROW_AT_EDGE];
/// The one test of the arrows on every page, which has to name them.
const ARROWS_FILE: &str = "src/ux/src/window/tests/page_walk/arrows.rs";
const WINDOW_TYPE: &str = "UiWindow";
/// The types of a place that the cursor can be on, and the type of a target of a click.
const PLACE_TYPES: [&str; 2] = ["Focus", "FieldId"];
const TARGET_TYPE: &str = "UiTargetId";
/// The type of a key with the names of its arrows, and the walks' names of the arrows.
const KEY_TYPE: &str = "Key";
const ARROW_KEYS: [&str; 4] = ["Up", "Down", "Left", "Right"];
const WALK_ARROWS: [&str; 4] = ["UP", "DOWN", "LEFT", "RIGHT"];
/// What sends an input to a window without the reader: the window's own methods, and the functions beside the reader.
const INPUT_METHODS: [&str; 2] = [rust_names::PERFORM, rust_names::TAKE_KEY];
const INPUT_FUNCTIONS: [&str; 5] = [
    rust_names::CHOOSE_PATH,
    rust_names::CLICK_BUTTON,
    rust_names::CLICK_ON,
    rust_names::CLICK_SIDEBAR_ROW,
    rust_names::PRESS_KEYS,
];
const ASSERTIONS: [&str; 3] = [
    rust_names::ASSERT,
    rust_names::ASSERT_EQ,
    rust_names::ASSERT_NE,
];
/// What the report says of each kind of place, and what it calls the files read together.
const READS_INSIDE: &str = "reads inside the window: read what the page shows";
const WRITES_A_PLACE: &str = "writes a place by hand: find the thing by its words";
const NAMES_AN_ARROW: &str =
    "names an arrow key: go to the thing by its words, or say where it lands";
const ACTS_ON_WINDOW: &str = "defines a helper that presses or clicks without the reader";
const PERFORMS_AN_INPUT: &str = "gives the window an input: press the key or click the thing";
const SENDS_AN_INPUT: &str =
    "sends an input that the test built: press the key or click the thing by its words";
const EVERY_FILE: &str = "all files";

/// What one file of tests has: its tests, its assertions, and its places of an old form, by line and form.
#[derive(Default)]
struct WindowTestFinder {
    tests: usize,
    assertions: usize,
    places: BTreeSet<(usize, &'static str)>,
}

impl WindowTestFinder {
    fn push(&mut self, place: Span, form: &'static str) {
        self.places.insert((place.start().line, form));
    }
}

impl<'tree> Visit<'tree> for WindowTestFinder {
    fn visit_item_fn(&mut self, function: &'tree ItemFn) {
        let mut attributes = function.attrs.iter();
        if attributes.any(|attribute| attribute.path().is_ident(rust_names::TEST)) {
            self.tests += 1;
        } else if takes_window(function) && sends_input(function) {
            self.push(function.sig.ident.span(), ACTS_ON_WINDOW);
        }
        visit::visit_item_fn(self, function);
    }

    fn visit_expr_method_call(&mut self, call: &'tree ExprMethodCall) {
        if let Some(form) = old_form_of(call) {
            self.push(call.method.span(), form);
        }
        if !ARROW_METHODS.iter().any(|method| call.method == method) {
            return visit::visit_expr_method_call(self, call);
        }
        self.visit_expr(&call.receiver);
        for thing in call.args.iter().skip(1) {
            self.visit_expr(thing);
        }
    }

    fn visit_expr_field(&mut self, field: &'tree ExprField) {
        let is_session =
            matches!(&field.member, Member::Named(name) if name == rust_names::SESSION);
        if is_session || is_window(&field.base) {
            self.push(field.member.span(), READS_INSIDE);
        }
        visit::visit_expr_field(self, field);
    }

    fn visit_expr_call(&mut self, call: &'tree ExprCall) {
        if matches!(&*call.func, Expr::Path(called) if is_target_type(&called.path)) {
            self.push(call.span(), WRITES_A_PLACE);
        }
        visit::visit_expr_call(self, call);
    }

    fn visit_pat_tuple_struct(&mut self, pattern: &'tree PatTupleStruct) {
        if is_target_type(&pattern.path) {
            self.push(pattern.span(), WRITES_A_PLACE);
        }
        visit::visit_pat_tuple_struct(self, pattern);
    }

    fn visit_path(&mut self, path: &'tree Path) {
        if is_place(path) {
            self.push(path.span(), WRITES_A_PLACE);
        }
        if is_arrow(path) {
            self.push(path.span(), NAMES_AN_ARROW);
        }
        visit::visit_path(self, path);
    }

    fn visit_macro(&mut self, called: &'tree Macro) {
        if ASSERTIONS.contains(&macro_name(called).as_str()) {
            self.assertions += 1;
        }
        match parse_macro(called) {
            Some(MacroArguments::Matches(parts)) => {
                let (value, pattern, guard) = *parts;
                self.visit_expr(&value);
                self.visit_pat(&pattern);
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
}

/// Whether an expression is the window: a value named for it, or what a method named for it gives.
fn is_window(expression: &Expr) -> bool {
    match expression {
        Expr::Path(value) => value.path.is_ident(rust_names::WINDOW),
        Expr::MethodCall(call) => call.method == rust_names::WINDOW,
        _ => false,
    }
}

/// The old form that a call of a method is: one that reads what the window knows and the page does not say, or one that
/// gives the window or its reader an input, the one argument of each.
fn old_form_of(call: &ExprMethodCall) -> Option<&'static str> {
    let gives_an_input = |method: &str| call.method == method && call.args.len() == 1;
    let reads_lights = call.method == rust_names::LIGHTS && is_window(&call.receiver);
    if call.method == rust_names::PAGE_ADDRESS || reads_lights {
        Some(READS_INSIDE)
    } else if gives_an_input(rust_names::PERFORM) {
        Some(PERFORMS_AN_INPUT)
    } else if gives_an_input(rust_names::SEND) {
        Some(SENDS_AN_INPUT)
    } else {
        None
    }
}

fn is_target_type(path: &Path) -> bool {
    last_name(path).is_some_and(|name| name == TARGET_TYPE)
}

/// Whether a path is a case or a function of a type of places, written after the type's name.
fn is_place(path: &Path) -> bool {
    let owner = path.segments.iter().rev().nth(1);
    owner.is_some_and(|owner| PLACE_TYPES.iter().any(|name| owner.ident == name))
}

fn is_arrow(path: &Path) -> bool {
    let names: Vec<String> = path
        .segments
        .iter()
        .map(|segment| segment.ident.to_string())
        .collect();
    match names.as_slice() {
        [name] => WALK_ARROWS.contains(&name.as_str()),
        [.., owner, name] => owner == KEY_TYPE && ARROW_KEYS.contains(&name.as_str()),
        [] => false,
    }
}

/// Whether a function takes a window that it may change, by itself or with more in one parameter.
fn takes_window(function: &ItemFn) -> bool {
    let mut types = function.sig.inputs.iter().filter_map(|input| match input {
        FnArg::Typed(parameter) => Some(&*parameter.ty),
        FnArg::Receiver(_) => None,
    });
    types.any(has_changeable_window)
}

fn has_changeable_window(parameter: &Type) -> bool {
    match parameter {
        Type::Reference(reference) => {
            let name = type_name(&reference.elem);
            reference.mutability.is_some() && name.is_some_and(|name| name == WINDOW_TYPE)
        }
        Type::Tuple(tuple) => tuple.elems.iter().any(has_changeable_window),
        _ => false,
    }
}

fn sends_input(function: &ItemFn) -> bool {
    let mut finder = InputFinder::default();
    finder.visit_item_fn(function);
    finder.is_found
}

/// Whether some code calls what sends a window an input without the reader.
#[derive(Default)]
struct InputFinder {
    is_found: bool,
}

impl<'tree> Visit<'tree> for InputFinder {
    fn visit_expr_method_call(&mut self, call: &'tree ExprMethodCall) {
        self.is_found |= INPUT_METHODS.iter().any(|method| call.method == method);
        visit::visit_expr_method_call(self, call);
    }

    fn visit_expr_call(&mut self, call: &'tree ExprCall) {
        if let Expr::Path(called) = &*call.func {
            let name = last_name(&called.path).unwrap_or_default();
            self.is_found |= INPUT_FUNCTIONS.contains(&name.as_str());
        }
        visit::visit_expr_call(self, call);
    }
}

/// The numbers of a file, or of every file together.
#[derive(Clone, Copy, Default)]
struct WindowTestCounts {
    tests: usize,
    assertions: usize,
    places: usize,
}

impl WindowTestCounts {
    fn from_finder(finder: &WindowTestFinder) -> WindowTestCounts {
        WindowTestCounts {
            tests: finder.tests,
            assertions: finder.assertions,
            places: finder.places.len(),
        }
    }

    fn add(&mut self, other: WindowTestCounts) {
        self.tests += other.tests;
        self.assertions += other.assertions;
        self.places += other.places;
    }

    fn to_line(self, name: &str) -> String {
        let WindowTestCounts {
            tests,
            assertions,
            places,
        } = self;
        format!("{name}: {tests} tests, {assertions} assertions, {places} places of an old form")
    }
}

/// Whether the check reads a file: one of the window's tests or of its walks.
fn is_read(path: &str) -> bool {
    let is_window_test = path.contains(WINDOW_FOLDER) && is_test_file(path);
    let is_test = is_window_test || path.contains(WALKS_FOLDER);
    path.ends_with(RUST_SUFFIX) && !path.contains(READER_FOLDER) && is_test
}

/// Whether a form is an old one in a file: the walks cannot reach the window's fields, which are private to its crate,
/// what they call a window is the system's, and what they send is a step for the page.
fn is_old_form(path: &str, form: &str) -> bool {
    match form {
        NAMES_AN_ARROW => !path.ends_with(ARROWS_FILE),
        READS_INSIDE | SENDS_AN_INPUT => path.contains(WINDOW_FOLDER),
        _ => true,
    }
}

/// Report each place of an old form and the numbers of each file, and fail only where a file cannot be read.
pub fn run(arguments: &[String], report: &mut Vec<String>) -> ExitCode {
    let mut files = if arguments.is_empty() {
        every_rust_file()
    } else {
        arguments.to_vec()
    };
    files.retain(|path| is_read(path));
    files.sort_unstable();
    let (trees, reading) = read_trees(&files);
    let mut lines = Vec::new();
    let mut all = WindowTestCounts::default();
    for (path, tree) in &trees {
        let mut finder = WindowTestFinder::default();
        finder.visit_file(tree);
        finder.places.retain(|(_, form)| is_old_form(path, form));
        let places = finder.places.iter();
        report.extend(places.map(|(line, form)| format!("{path}:{line}: {form}")));
        let counts = WindowTestCounts::from_finder(&finder);
        lines.push(counts.to_line(path));
        all.add(counts);
    }
    report.append(&mut lines);
    report.push(all.to_line(EVERY_FILE));
    report_mode_exit_code(reading)
}
