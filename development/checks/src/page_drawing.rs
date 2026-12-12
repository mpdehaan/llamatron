// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The check of how pages draw (CLAUDE.md, "Drawing"): a page says what to show and the shared widgets how,
//! so no page counts a text's characters (a width is in terminal
//! cells, by the one cell-width function), pads or aligns text with a format's width, or writes a box character of
//! its own; and no page or dialog builds a setting's field itself, by a field's own constructor or a gauge's helper,
//! since the shared field builder draws every setting from its declaration. It reads the pages of
//! `src/tracker/src/pages/` and the dialogs of `src/tracker/src/dialogs/` by their syntax trees, and the widgets of
//! `src/tracker/src/fields/` for character counts alone, since padding text and drawing boxes are a widget's own work.
//!
//! Run with no arguments, it reads every page, dialog and widget, and reports each page it lists as still building
//! fields itself that no longer does; with files named, each of them as a page, or, after `--widgets`, as a widget. It
//! prints each place a page draws for itself, and fails where it prints any.

use std::collections::BTreeSet;
use std::process::ExitCode;

use proc_macro2::{Span, TokenTree};
use syn::visit::Visit;
use syn::{Expr, ExprCall, ExprMethodCall, Lit, Macro, UsePath};

use crate::{every_file, exit_code, is_test_file, read_trees, rust_names, RUST_SUFFIX, SAMPLES};

/// The pages and dialogs read, held to every rule.
const PAGE_FOLDERS: [&str; 2] = ["src/tracker/src/pages", "src/tracker/src/dialogs"];
/// The shared widgets, held to measuring in cells alone, and the option that reads the files named as widgets.
const WIDGETS_FOLDER: &str = "src/tracker/src/fields";
const WIDGETS_FLAG: &str = "--widgets";
/// The macros whose first text is a format, and the marks of a format's alignment.
const FORMAT_MACROS: [&str; 4] = [
    rust_names::FORMAT,
    rust_names::WRITE,
    rust_names::WRITELN,
    rust_names::PRINT,
];
const ALIGNMENTS: [char; 3] = ['<', '^', '>'];
const PLACEHOLDER_OPEN: char = '{';
const PLACEHOLDER_CLOSE: char = '}';
const SPEC_MARK: char = ':';
/// The block of box-drawing characters.
const BOX_FIRST: char = '\u{2500}';
const BOX_LAST: char = '\u{257F}';
/// A field's type, the constructors of its fields for a setting, and the module of a gauge's helpers.
const FIELD: &str = "Field";
const FIELD_CONSTRUCTORS: [&str; 7] = [
    rust_names::NUMBER,
    rust_names::CHOICE,
    rust_names::TOGGLE,
    rust_names::TOGGLE_FROM,
    rust_names::PICKER,
    rust_names::STEPPED_PICKER,
    rust_names::TEXT,
];
const GAUGES: &str = rust_names::GAUGES;
/// The pages and dialogs that still build a setting's field themselves, each waiting for the user's yes to stay or to
/// move onto the shared field builder.
const FIELD_BUILDING_PAGES: [&str; 7] = [
    // 1257 A: a Drift's cells are declared on the Drift; the page keeps drawing them itself.
    "src/tracker/src/pages/generators/drift_values.rs",
    // 1257 A: the tracks a generator names are declared on it; the page keeps drawing them itself.
    "src/tracker/src/pages/generators/editors.rs",
    // 1257 A: a Musician's sections are objects it lists, Plays and Played declared on each; the page keeps drawing
    // them itself.
    "src/tracker/src/pages/generators/musician_sections.rs",
    // 1215 A: a draw's slots and their count are declared on the draw; the page keeps drawing them itself.
    "src/tracker/src/pages/set/draws_page/mod.rs",
    // 1257 A: a kind of section's chords are declared on it; the page keeps drawing them itself.
    "src/tracker/src/pages/wizard/chords_row.rs",
    // 1257 A: a section's Who plays is declared on it; the page keeps drawing it itself.
    "src/tracker/src/pages/wizard/form_tab.rs",
    // 1257 A: a player's Sound is declared on it; the page keeps drawing it itself.
    "src/tracker/src/pages/wizard/wizard_ref.rs",
];
/// What a report says.
const COUNTS_CHARACTERS: &str =
    "counts characters: a width is in cells, by the one cell-width function";
const ALIGNS_TEXT: &str = "pads or aligns text with a format's width: a widget pads, in cells";
const DRAWS_BOXES: &str = "writes a box character: a frame or grid builder draws boxes";
const BUILDS_FIELDS: &str =
    "builds a setting's field itself: the shared field builder draws it from its declaration";
const NO_LONGER_BUILDS: &str =
    "is listed as building fields itself but no longer does: take it off the list";

/// Whether a text holds a box-drawing character.
fn holds_box(text: &str) -> bool {
    text.chars()
        .any(|character| (BOX_FIRST..=BOX_LAST).contains(&character))
}

/// Whether a format holds a placeholder that aligns, such as `{name:<width$}` or `{:^8}`.
fn aligns(format: &str) -> bool {
    let mut rest = format;
    while let Some(open) = rest.find(PLACEHOLDER_OPEN) {
        let after = &rest[open + PLACEHOLDER_OPEN.len_utf8()..];
        if after.starts_with(PLACEHOLDER_OPEN) {
            rest = &after[PLACEHOLDER_OPEN.len_utf8()..];
            continue;
        }
        let Some(close) = after.find(PLACEHOLDER_CLOSE) else {
            return false;
        };
        let placeholder = &after[..close];
        if let Some((_, spec)) = placeholder.split_once(SPEC_MARK) {
            if spec
                .chars()
                .any(|character| ALIGNMENTS.contains(&character))
            {
                return true;
            }
        }
        rest = &after[close..];
    }
    false
}

/// Whether a call is of a field's constructor for a setting, such as `Field::number(..)`.
fn is_field_constructor(call: &ExprCall) -> bool {
    let Expr::Path(function) = &*call.func else {
        return false;
    };
    let segments: Vec<String> = function
        .path
        .segments
        .iter()
        .map(|segment| segment.ident.to_string())
        .collect();
    match segments.as_slice() {
        [.., owner, constructor] => {
            owner == FIELD && FIELD_CONSTRUCTORS.contains(&constructor.as_str())
        }
        _ => false,
    }
}

/// What a file is held to: a page to every rule, a page's tests to every rule but building fields, which a test may
/// do to say what it expects, and a widget only to measuring in cells, since padding text and drawing boxes are a
/// widget's own work.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
enum RuleScope {
    #[default]
    Page,
    PageTests,
    Widget,
}

/// The places a page draws for itself, by line, as the walk of its syntax tree finds them.
#[derive(Default)]
struct PageDrawingFinder {
    found: Vec<(usize, &'static str)>,
    reading: RuleScope,
}

impl PageDrawingFinder {
    /// Note a place, by the line its span starts on.
    fn note(&mut self, span: Span, why: &'static str) {
        self.found.push((span.start().line, why));
    }
}

impl<'tree> Visit<'tree> for PageDrawingFinder {
    fn visit_expr_method_call(&mut self, call: &'tree ExprMethodCall) {
        let counts = call.method == rust_names::COUNT
            && matches!(&*call.receiver, Expr::MethodCall(inner) if inner.method == rust_names::CHARS);
        if counts {
            self.note(call.method.span(), COUNTS_CHARACTERS);
        }
        syn::visit::visit_expr_method_call(self, call);
    }

    fn visit_expr_call(&mut self, call: &'tree ExprCall) {
        if self.reading == RuleScope::Page && is_field_constructor(call) {
            self.note(call.paren_token.span.open(), BUILDS_FIELDS);
        }
        syn::visit::visit_expr_call(self, call);
    }

    fn visit_use_path(&mut self, used: &'tree UsePath) {
        if self.reading == RuleScope::Page && used.ident == GAUGES {
            self.note(used.ident.span(), BUILDS_FIELDS);
        }
        syn::visit::visit_use_path(self, used);
    }

    fn visit_path(&mut self, path: &'tree syn::Path) {
        let gauge = path.segments.iter().find(|segment| segment.ident == GAUGES);
        if let Some(gauge) = gauge.filter(|_| self.reading == RuleScope::Page) {
            self.note(gauge.ident.span(), BUILDS_FIELDS);
        }
        syn::visit::visit_path(self, path);
    }

    fn visit_lit(&mut self, literal: &'tree Lit) {
        if self.reading == RuleScope::Widget {
            return;
        }
        let text = match literal {
            Lit::Str(text) => text.value(),
            Lit::Char(character) => character.value().to_string(),
            _ => String::new(),
        };
        if holds_box(&text) {
            self.note(literal.span(), DRAWS_BOXES);
        }
        syn::visit::visit_lit(self, literal);
    }

    fn visit_macro(&mut self, called: &'tree Macro) {
        if self.reading == RuleScope::Widget {
            syn::visit::visit_macro(self, called);
            return;
        }
        let is_format = called
            .path
            .get_ident()
            .is_some_and(|name| FORMAT_MACROS.contains(&name.to_string().as_str()));
        for token in called.tokens.clone() {
            let TokenTree::Literal(literal) = token else {
                continue;
            };
            let Ok(Lit::Str(text)) = syn::parse_str::<Lit>(&literal.to_string()) else {
                continue;
            };
            if is_format && aligns(&text.value()) {
                self.note(literal.span(), ALIGNS_TEXT);
            }
            if holds_box(&text.value()) {
                self.note(literal.span(), DRAWS_BOXES);
            }
        }
        syn::visit::visit_macro(self, called);
    }
}

/// Each place a page draws for itself, by line.
fn places_of(tree: &syn::File, reading: RuleScope) -> Vec<(usize, &'static str)> {
    let mut finder = PageDrawingFinder {
        reading,
        ..PageDrawingFinder::default()
    };
    finder.visit_file(tree);
    finder.found
}

/// Whether the check reads a file: a Rust file that is not one of the check's samples.
fn is_read(path: &str) -> bool {
    path.ends_with(RUST_SUFFIX) && !path.starts_with(SAMPLES)
}

/// Which files a run reads: every page, dialog and widget, or the files named, as pages or, after `--widgets`, as
/// widgets, as the check's own tests read a widget sample.
#[derive(Clone, Copy, PartialEq, Eq)]
enum FilesRead {
    Every,
    NamedPages,
    NamedWidgets,
}

impl FilesRead {
    /// Which files the arguments name, and the files.
    fn of(arguments: &[String]) -> (FilesRead, Vec<String>) {
        match arguments.split_first() {
            None => {
                let mut every = Vec::new();
                for folder in PAGE_FOLDERS.iter().chain([&WIDGETS_FOLDER]) {
                    every_file(std::path::Path::new(folder), &mut every);
                }
                (FilesRead::Every, every)
            }
            Some((first, rest)) if first == WIDGETS_FLAG => {
                (FilesRead::NamedWidgets, rest.to_vec())
            }
            Some(_) => (FilesRead::NamedPages, arguments.to_vec()),
        }
    }
}

/// What a file is held to, by where it stands: a file named outside the folders read is a page.
fn scope_of(path: &str, read: FilesRead) -> RuleScope {
    let is_in_pages = PAGE_FOLDERS.iter().any(|folder| path.starts_with(folder));
    if read == FilesRead::NamedWidgets || path.starts_with(WIDGETS_FOLDER) {
        RuleScope::Widget
    } else if is_in_pages && is_test_file(path) {
        RuleScope::PageTests
    } else {
        RuleScope::Page
    }
}

/// Report each place a file draws for itself, but a page's building of fields where the page is listed as still doing
/// so, which puts it among the pages found building.
fn report_places<'p>(
    path: &'p str,
    places: &[(usize, &'static str)],
    building: &mut BTreeSet<&'p str>,
    report: &mut Vec<String>,
) {
    for (line, why) in places {
        if *why == BUILDS_FIELDS && FIELD_BUILDING_PAGES.contains(&path) {
            building.insert(path);
        } else {
            report.push(format!("{path}:{line}: {why}"));
        }
    }
}

/// Report every place a page draws for itself, and every page listed as building fields itself that no longer does;
/// fail where there is one or a file cannot be read.
pub fn run(arguments: &[String], report: &mut Vec<String>) -> ExitCode {
    let (read, mut files) = FilesRead::of(arguments);
    files.retain(|path| is_read(path));
    let (trees, reading) = read_trees(&files);
    let mut building = BTreeSet::new();
    for (path, tree) in &trees {
        let places = places_of(tree, scope_of(path, read));
        report_places(path, &places, &mut building, report);
    }
    let no_longer = FIELD_BUILDING_PAGES
        .iter()
        .filter(|listed| !building.contains(*listed));
    for listed in no_longer.filter(|_| read == FilesRead::Every) {
        report.push(format!("{listed}: {NO_LONGER_BUILDS}"));
    }
    exit_code(report, reading)
}
