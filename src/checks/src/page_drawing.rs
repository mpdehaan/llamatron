// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The check of how pages draw (.claude/rules/UX_DRAWING.md, "Drawing"): a page says what to show and the shared widgets how,
//! so outside the bespoke layouts the user agreed to, no page counts a text's characters (a width is in terminal
//! cells, by the one cell-width function), pads or aligns text with a format's width, or writes a box character of
//! its own. It reads the pages of `src/tracker/src/screens/` by their syntax trees, and the widgets of
//! `src/tracker/src/forms/` for character counts alone, since padding text and drawing boxes are a widget's own work.
//!
//! Run with no arguments, it reads every page and widget; with files named, each of them as a page, or, after
//! `--widgets`, as a widget. It prints each place a page draws for itself, and fails where it prints any.
// Every item another module uses says what its name and signature cannot (.claude/rules/RUST.md).
#![warn(missing_docs)]

use std::process::ExitCode;

use llamatron_checks::every_file;
use llamatron_names::words;
use proc_macro2::{Span, TokenTree};
use syn::visit::Visit;
use syn::{Expr, ExprMethodCall, Lit, Macro};

/// The pages read, a Rust file's suffix, and the samples of the checks' own tests, which break the rules on purpose.
const PAGES_FOLDER: &str = "src/tracker/src/screens";
/// The shared widgets, held to measuring in cells alone, and the option that reads the files named as widgets.
const WIDGETS_FOLDER: &str = "src/tracker/src/forms";
const WIDGETS_FLAG: &str = "--widgets";
const SAMPLES: &str = "src/checks/tests/data/";
const RUST_SUFFIX: &str = ".rs";
/// The bespoke layouts, which draw their bodies by hand on the canvas,: Arrange's grid, its
/// details and Scene View, the pattern editor's grids, the main screen's cells and the title card; a path ending in a
/// slash is a folder, every file in it bespoke.
const BESPOKE: [&str; 8] = [
    "src/tracker/src/screens/arrange/arrange_page/",
    "src/tracker/src/screens/arrange/grid.rs",
    "src/tracker/src/screens/arrange/details.rs",
    "src/tracker/src/screens/arrange/scene_view.rs",
    "src/tracker/src/screens/pattern/pattern_editor.rs",
    "src/tracker/src/screens/pattern/rows_view.rs",
    "src/tracker/src/screens/main_page.rs",
    "src/tracker/src/screens/title_card.rs",
];
/// What ends a path that names a folder.
const FOLDER_MARK: char = '/';
/// The calls a character count is made of.
const CHARACTERS: &str = words::CHARS;
const COUNT: &str = words::COUNT;
/// The macros whose first text is a format, and the marks of a format's alignment.
const FORMAT_MACROS: [&str; 4] = [words::FORMAT, words::WRITE, words::WRITELN, words::PRINT];
const ALIGNMENTS: [char; 3] = ['<', '^', '>'];
const PLACEHOLDER_OPEN: char = '{';
const PLACEHOLDER_CLOSE: char = '}';
const SPEC_MARK: char = ':';
/// The block of box-drawing characters.
const BOX_FIRST: char = '\u{2500}';
const BOX_LAST: char = '\u{257F}';
/// What a report says, and what the check exits with where it reports anything or cannot read a file.
const COUNTS_CHARACTERS: &str =
    "counts characters: a width is in cells, by the one cell-width function";
const ALIGNS_TEXT: &str = "pads or aligns text with a format's width: a widget pads, in cells";
const DRAWS_BOXES: &str = "writes a box character: a frame or grid builder draws boxes";
const UNREADABLE: &str = "cannot be read";
const UNPARSED: &str = "cannot be parsed";
const REPORTED: u8 = 1;
const FAILED: u8 = 2;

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

/// What a file is held to: a page to every rule, a widget only to measuring in cells, since padding text and drawing
/// boxes are a widget's own work.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
enum Reading {
    #[default]
    Page,
    Widget,
}

/// The places a page draws for itself, by line, as the walk of its syntax tree finds them.
#[derive(Default)]
struct Finder {
    found: Vec<(usize, &'static str)>,
    reading: Reading,
}

impl Finder {
    /// Note a place, by the line its span starts on.
    fn note(&mut self, span: Span, why: &'static str) {
        self.found.push((span.start().line, why));
    }
}

impl<'tree> Visit<'tree> for Finder {
    fn visit_expr_method_call(&mut self, call: &'tree ExprMethodCall) {
        let counts = call.method == COUNT
            && matches!(&*call.receiver, Expr::MethodCall(inner) if inner.method == CHARACTERS);
        if counts {
            self.note(call.method.span(), COUNTS_CHARACTERS);
        }
        syn::visit::visit_expr_method_call(self, call);
    }

    fn visit_lit(&mut self, literal: &'tree Lit) {
        if self.reading == Reading::Widget {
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
        if self.reading == Reading::Widget {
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

/// Each place a page draws for itself, by line, or why the file cannot be read.
fn places_of(path: &str, reading: Reading) -> Result<Vec<(usize, &'static str)>, String> {
    let text = std::fs::read_to_string(path).map_err(|_| format!("{path}: {UNREADABLE}"))?;
    let tree =
        syn::parse_file(&text).map_err(|problem| format!("{path}: {UNPARSED}: {problem}"))?;
    let mut finder = Finder {
        reading,
        ..Finder::default()
    };
    finder.visit_file(&tree);
    Ok(finder.found)
}

/// Whether the check reads a file: a Rust page, neither bespoke nor a sample.
fn is_read(path: &str) -> bool {
    let bespoke = BESPOKE
        .iter()
        .any(|place| path == *place || (place.ends_with(FOLDER_MARK) && path.starts_with(place)));
    path.ends_with(RUST_SUFFIX) && !path.starts_with(SAMPLES) && !bespoke
}

/// Report every place a page draws for itself, and fail where there is one or a file cannot be read.
fn main() -> ExitCode {
    let mut named: Vec<String> = std::env::args().skip(1).collect();
    // The files named after --widgets are read as widgets, as the check's own tests read a widget sample.
    let named_widgets = named.first().is_some_and(|first| first == WIDGETS_FLAG);
    if named_widgets {
        named.remove(0);
    }
    let files = if named.is_empty() {
        let mut every = Vec::new();
        every_file(std::path::Path::new(PAGES_FOLDER), &mut every);
        every_file(std::path::Path::new(WIDGETS_FOLDER), &mut every);
        every
    } else {
        named
    };
    let (mut reported, mut unreadable) = (false, false);
    for path in files.iter().filter(|path| is_read(path)) {
        let reading = if named_widgets || path.starts_with(WIDGETS_FOLDER) {
            Reading::Widget
        } else {
            Reading::Page
        };
        match places_of(path, reading) {
            Ok(found) => {
                for (line, why) in found {
                    println!("{path}:{line}: {why}");
                    reported = true;
                }
            }
            Err(problem) => {
                eprintln!("{problem}");
                unreadable = true;
            }
        }
    }
    if unreadable {
        ExitCode::from(FAILED)
    } else if reported {
        ExitCode::from(REPORTED)
    } else {
        ExitCode::SUCCESS
    }
}
