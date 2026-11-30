// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The check of named values' reader of Rust (.claude/rules/STYLE.md, "Every value with a meaning is named"): each file
//! named on the command line is parsed into its syntax tree, and every literal typed in place is printed, one a line,
//! as `path:line: literal`. A number other than 0 and 1, and a text that is a name (lowercase words joined by
//! underscores, such as `osc2_pitch`), and a single character, are typed in place unless they stand where a value is
//! given its name: a number or a character inside a constant or a static, as the whole value of a `let` (a plain value,
//! or a tuple or list of them), or in an attribute. A repeated value's length is read even where a `let` names the
//! value, such as the 3 of `[0; 3]`, since the name does not say what the length counts. A name is given its name only in the names crate, so a constant elsewhere that retypes one is reported.
//! A macro's tokens are read as the expressions they hold. Its format is a text a person may see or a name the program
//! makes, and is reported where it holds a word, which belongs in a template of the strings crate or the names crate;
//! a test's, a panic's and the comparer's formats are passed over, since no person sees them in the program. A text
//! passed to a function or a method that holds a space or a capital, a sentence or a format's name, is reported too,
//! outside the tests and the comparer, but for an `expect`'s, which is a bug's report.
//!
//! Run with no arguments, it reads the lines of `src/` the working tree adds to the last commit, and every line of a
//! file git does not track yet, so that nothing new breaks the rule while older lines are cleaned; with `--everything`
//! it reads every line of `src/`; with files named, every line of each. It fails where it reports anything. The places
//! where names are defined, the program's shown texts and the generated tables are passed over.
// Every item another module uses says what its name and signature cannot (.claude/rules/RUST.md).
#![warn(missing_docs)]

use std::collections::{BTreeMap, BTreeSet};
use std::process::{Command, ExitCode};

use llamatron_checks::every_file;
use llamatron_names::characters;
use llamatron_names::words;
use proc_macro2::Span;
use syn::punctuated::Punctuated;
use syn::visit::{self, Visit};
use syn::{Expr, ExprLit, Lit, Local, Macro, Token};

/// The comma between a hunk's first line and its count of lines, such as +12,3.
const HUNK_COUNT_SEPARATOR: char = ',';

/// The numbers that need no name, in their plain sense.
const PLAIN_NUMBERS: [&str; 4] = ["0", "1", "0.0", "1.0"];
/// The separator between words of a name.
const WORD_JOINER: char = '_';
/// The macros whose first argument is a format, shown text the check passes over, and those whose format follows a
/// first argument of their own, such as the condition of `assert!` or the writer of `write!`.
const FORMAT_FIRST: [&str; 9] = [
    words::FORMAT,
    words::PRINT,
    words::PRINTLN,
    words::EPRINT,
    words::EPRINTLN,
    words::PANIC,
    words::UNREACHABLE,
    words::TODO,
    words::UNIMPLEMENTED,
];
const FORMAT_SECOND: [&str; 4] = [
    words::ASSERT,
    words::DEBUG_ASSERT,
    words::WRITE,
    words::WRITELN,
];
const FORMAT_THIRD: [&str; 4] = [
    words::ASSERT_EQ,
    words::ASSERT_NE,
    words::DEBUG_ASSERT_EQ,
    words::DEBUG_ASSERT_NE,
];
/// Where a format stands among a macro's arguments: first, second or third.
const FIRST_PLACE: usize = 0;
const SECOND_PLACE: usize = 1;
const THIRD_PLACE: usize = 2;
/// What the check prints when a file cannot be read or parsed, and when a literal is typed in place; its exits.
const UNREADABLE: &str = "cannot be read";
const UNPARSED: &str = "cannot be parsed";
/// The comma between the literals one line types in place.
const LITERALS_JOIN: &str = ", ";
const TYPED_IN_PLACE: &str = "typed in place: name it (.claude/rules/STYLE.md)";
const COUNTED: &str = "lines type a value in place";
const REPORTED: u8 = 1;
const FAILED: u8 = 2;
/// The flag that reads every line, the folder read, a Rust file's suffix, built output, and the places where names
/// are defined or shown text lives, never read.
const EVERYTHING: &str = "--everything";
const RUST_FOLDER: &str = words::SRC;
const RUST_SUFFIX: &str = ".rs";
const BUILT: &str = "/target/";
const DEFINING_PLACES: [&str; 8] = [
    "src/names/",
    "src/strings/src/texts/",
    "src/strings/src/plugin_texts/",
    "src/model/src/schema/tables/",
    "src/model/src/fundamentals/tables/",
    "src/model/src/values/tables/",
    "src/tracker/src/tables/",
    "src/checks/tests/data/",
];
/// The git commands the check reads a change by: its diff from the last commit with no lines of context, and the files
/// git does not track yet, leaving out what it ignores; and how a diff marks a file, its hunks and its added lines.
const GIT: &str = words::GIT;
const DIFF_ARGUMENTS: [&str; 5] = [words::DIFF, "HEAD", "-U0", "--", RUST_FOLDER];
const UNTRACKED_ARGUMENTS: [&str; 5] = [
    "ls-files",
    "--others",
    "--exclude-standard",
    "--",
    RUST_FOLDER,
];
const ADDED_FILE: &str = "+++ b/";
const OTHER_FILE: &str = "+++ ";
const HUNK: &str = "@@";
const HUNK_START: char = '+';
const ADDED_LINE: &str = "+";

/// The macros whose format is a text a person may see or a name the program makes, which holds no word typed in place;
/// the failure messages of `panic!` and the asserts are a test's or a bug's report, and are passed over.
const TEXT_MACROS: [&str; 7] = [
    words::FORMAT,
    words::PRINT,
    words::PRINTLN,
    words::EPRINT,
    words::EPRINTLN,
    words::WRITE,
    words::WRITELN,
];
/// The places whose formats are no text a person sees: the tests, and the comparer's printout of what a step made.
const UNSEEN_PLACES: [&str; 3] = ["/tests/", "/tests.rs", "src/compare/"];
/// The methods whose text is a bug's report, as a panic's is: what a value always holds, when it does not.
const BUG_REPORTS: [&str; 2] = [words::EXPECT, words::EXPECT_ERR];
/// The fewest letters in a row that make a word in a format, past its fields.
const FEWEST_LETTERS: usize = 2;
/// What the check prints for a format holding words.
const FORMAT_SHOWN: &str = words::FORMAT;

/// Whether a format holds a word outside its fields, such as the "no pattern called" of "no pattern called ({name})".
fn has_words(format: &str) -> bool {
    let mut outside = String::new();
    let mut depth = 0;
    for character in format.chars() {
        match character {
            characters::OPENING_BRACE => depth += 1,
            characters::CLOSING_BRACE => depth = (depth - 1).max(0),
            _ if depth == 0 => outside.push(character),
            _ => {}
        }
    }
    let mut run = 0;
    for character in outside.chars() {
        run = if character.is_alphabetic() {
            run + 1
        } else {
            0
        };
        if run >= FEWEST_LETTERS {
            return true;
        }
    }
    false
}

/// The macro that makes a list, whose tokens are an array's or a repeated value's, and the macro that matches a value
/// against a pattern.
const LIST_MACRO: &str = words::VEC;
const MATCHES_MACRO: &str = words::MATCHES;

/// A `matches!`'s tokens: the value, the pattern it is matched against, and the guard after `if`, if any.
fn parse_matches(
    input: syn::parse::ParseStream<'_>,
) -> syn::Result<(Expr, syn::Pat, Option<Expr>)> {
    let value: Expr = input.parse()?;
    input.parse::<Token![,]>()?;
    let pattern = syn::Pat::parse_multi_with_leading_vert(input)?;
    let guard = if input.peek(Token![if]) {
        input.parse::<Token![if]>()?;
        Some(input.parse::<Expr>()?)
    } else {
        None
    };
    // A trailing comma may close it.
    let _ = input.parse::<Option<Token![,]>>()?;
    Ok((value, pattern, guard))
}

/// A macro's tokens inside square brackets, so that they parse as the array or the repeated value they hold.
fn quote_list(tokens: &proc_macro2::TokenStream) -> proc_macro2::TokenStream {
    let bracketed = proc_macro2::Group::new(proc_macro2::Delimiter::Bracket, tokens.clone());
    proc_macro2::TokenStream::from(proc_macro2::TokenTree::Group(bracketed))
}

/// Whether a text is a name used as a value: lowercase words of letters and digits joined by underscores.
fn is_name(text: &str) -> bool {
    let mut characters = text.chars();
    let starts_with_letter = characters
        .next()
        .is_some_and(|first| first.is_ascii_lowercase());
    let joined_words = text.split(WORD_JOINER).all(|word| !word.is_empty());
    let lowercase = text.chars().all(|character| {
        character.is_ascii_lowercase() || character.is_ascii_digit() || character == WORD_JOINER
    });
    starts_with_letter && joined_words && lowercase
}

/// A literal as the check reports it, where it is typed in place: a number other than 0 and 1, or a name in quotes.
fn reported(literal: &Lit) -> Option<String> {
    match literal {
        Lit::Int(number) => {
            let digits = number.base10_digits();
            (!PLAIN_NUMBERS.contains(&digits)).then(|| digits.to_string())
        }
        Lit::Float(number) => {
            let digits = number.base10_digits();
            (!PLAIN_NUMBERS.contains(&digits)).then(|| digits.to_string())
        }
        Lit::Str(text) => {
            let value = text.value();
            is_name(&value).then(|| format!("\"{value}\""))
        }
        Lit::ByteStr(bytes) => {
            let value = String::from_utf8_lossy(&bytes.value()).to_string();
            is_name(&value).then(|| format!("b\"{value}\""))
        }
        // A single character has a meaning, such as a separator or a mark drawn, and is named as a number is.
        Lit::Char(character) => Some(format!("{:?}", character.value())),
        _ => None,
    }
}

/// Whether an expression is a plain value, which a `let` gives a name: a literal, a negated one, a constant's path,
/// or a tuple or a list of plain values.
fn is_plain(expression: &Expr) -> bool {
    match expression {
        Expr::Lit(_) | Expr::Path(_) => true,
        Expr::Unary(unary) => matches!(*unary.expr, Expr::Lit(_)),
        Expr::Tuple(tuple) => tuple.elems.iter().all(is_plain),
        Expr::Array(array) => array.elems.iter().all(is_plain),
        Expr::Repeat(repeat) => is_plain(&repeat.expr) && is_plain(&repeat.len),
        Expr::Reference(reference) => is_plain(&reference.expr),
        Expr::Paren(inner) => is_plain(&inner.expr),
        _ => false,
    }
}

/// The literals of a file typed in place, each with its line.
struct Finder {
    found: Vec<(usize, String)>,
    /// Whether the formats read are texts a person may see, which they are not in a test or the comparer.
    reads_formats: bool,
    /// Whether the literals read are a constant's or a static's value, which gives its numbers their names but may not
    /// retype a name, every name being defined once in the names crate.
    defining: bool,
}

impl Finder {
    /// Note a literal where it is typed in place.
    fn note(&mut self, literal: &Lit, span: Span) {
        let is_text = matches!(literal, Lit::Str(_) | Lit::ByteStr(_));
        if self.defining && !is_text {
            return;
        }
        if let Some(shown) = reported(literal) {
            self.found.push((span.start().line, shown));
        }
    }

    /// Read a constant's or a static's value for the names it retypes, its numbers being named by it.
    fn read_definition(&mut self, value: &Expr) {
        let was_defining = self.defining;
        self.defining = true;
        self.visit_expr(value);
        self.defining = was_defining;
    }

    /// Read the lengths of the repeated values inside a plain value, each a number with a meaning of its own.
    fn read_repeat_lengths(&mut self, value: &Expr) {
        match value {
            Expr::Repeat(repeat) => {
                self.visit_expr(&repeat.len);
                self.read_repeat_lengths(&repeat.expr);
            }
            Expr::Tuple(tuple) => tuple
                .elems
                .iter()
                .for_each(|item| self.read_repeat_lengths(item)),
            Expr::Array(array) => array
                .elems
                .iter()
                .for_each(|item| self.read_repeat_lengths(item)),
            Expr::Reference(reference) => self.read_repeat_lengths(&reference.expr),
            Expr::Paren(inner) => self.read_repeat_lengths(&inner.expr),
            _ => {}
        }
    }

    /// Read a macro's tokens as the expressions they hold, passing over its format text; a macro whose tokens are no
    /// list of expressions, such as one of statements, is read for nothing.
    fn read_macro(&mut self, called: &Macro) {
        let name = called
            .path
            .segments
            .last()
            .map(|segment| segment.ident.to_string())
            .unwrap_or_default();
        let format_place = if FORMAT_FIRST.contains(&name.as_str()) {
            Some(FIRST_PLACE)
        } else if FORMAT_SECOND.contains(&name.as_str()) {
            Some(SECOND_PLACE)
        } else if FORMAT_THIRD.contains(&name.as_str()) {
            Some(THIRD_PLACE)
        } else {
            None
        };
        // A `matches!` holds a value, a pattern and perhaps a guard, each read.
        if name == MATCHES_MACRO {
            if let Ok((value, pattern, guard)) = called.parse_body_with(parse_matches) {
                self.visit_expr(&value);
                self.visit_pat(&pattern);
                if let Some(guard) = guard {
                    self.visit_expr(&guard);
                }
            }
            return;
        }
        // A list made by `vec!` is read as the array or the repeated value it holds, such as `vec![0.0; 128]`.
        if name == LIST_MACRO {
            let tokens = &called.tokens;
            if let Ok(list) = syn::parse2::<Expr>(quote_list(tokens)) {
                self.visit_expr(&list);
            }
            return;
        }
        let Ok(arguments) = called.parse_body_with(Punctuated::<Expr, Token![,]>::parse_terminated)
        else {
            return;
        };
        for (place, argument) in arguments.iter().enumerate() {
            let is_format = Some(place) == format_place
                && matches!(
                    argument,
                    Expr::Lit(ExprLit {
                        lit: Lit::Str(_),
                        ..
                    })
                );
            if !is_format {
                self.visit_expr(argument);
                continue;
            }
            let is_text = TEXT_MACROS.contains(&name.as_str());
            if let (
                true,
                true,
                Expr::Lit(ExprLit {
                    lit: Lit::Str(format),
                    ..
                }),
            ) = (self.reads_formats, is_text, argument)
            {
                if has_words(&format.value()) {
                    let shown = format!("{FORMAT_SHOWN} {:?}", format.value());
                    self.found.push((format.span().start().line, shown));
                }
            }
        }
    }
}

impl<'tree> Visit<'tree> for Finder {
    /// A literal in an expression.
    fn visit_expr_lit(&mut self, literal: &'tree ExprLit) {
        self.note(&literal.lit, literal.lit.span());
    }

    /// A constant gives its numbers their names, and is read only for the names it retypes.
    fn visit_item_const(&mut self, constant: &'tree syn::ItemConst) {
        self.read_definition(&constant.expr);
    }

    /// A static gives its numbers their names, as a constant does.
    fn visit_item_static(&mut self, static_item: &'tree syn::ItemStatic) {
        self.read_definition(&static_item.expr);
    }

    /// An associated constant, inside an `impl`, gives its number its name too.
    fn visit_impl_item_const(&mut self, constant: &'tree syn::ImplItemConst) {
        self.read_definition(&constant.expr);
    }

    /// A module of tests holds no text a person sees.
    fn visit_item_mod(&mut self, module: &'tree syn::ItemMod) {
        let is_test = module.attrs.iter().any(|attribute| {
            attribute.path().is_ident(words::CFG)
                && attribute
                    .parse_args::<syn::Ident>()
                    .is_ok_and(|argument| argument == words::TEST)
        });
        let was_reading = self.reads_formats;
        self.reads_formats = was_reading && !is_test;
        visit::visit_item_mod(self, module);
        self.reads_formats = was_reading;
    }

    /// An attribute's literals configure the compiler, and are passed over.
    fn visit_attribute(&mut self, _attribute: &'tree syn::Attribute) {}

    /// A `let` whose whole value is plain gives it a name; any other's value is read.
    fn visit_local(&mut self, local: &'tree Local) {
        if let Some(init) = &local.init {
            if is_plain(&init.expr) && init.diverge.is_none() {
                // The value is named, but a type the name is given, such as a list's length, is still read, and so is
                // the length of a repeated value, such as the 3 of `[0; 3]`, which the name does not name.
                self.visit_pat(&local.pat);
                self.read_repeat_lengths(&init.expr);
                return;
            }
        }
        visit::visit_local(self, local);
    }

    /// A macro's arguments, in an expression or a statement.
    fn visit_macro(&mut self, called: &'tree Macro) {
        self.read_macro(called);
    }

    /// A function's arguments, each text among them read for a sentence or a name typed in place.
    fn visit_expr_call(&mut self, call: &'tree syn::ExprCall) {
        self.read_arguments(call.args.iter());
        visit::visit_expr_call(self, call);
    }

    /// A method's arguments, read as a function's are, but for a bug's report.
    fn visit_expr_method_call(&mut self, call: &'tree syn::ExprMethodCall) {
        let method = call.method.to_string();
        if !BUG_REPORTS.contains(&method.as_str()) {
            self.read_arguments(call.args.iter());
        }
        visit::visit_expr_method_call(self, call);
    }
}

impl Finder {
    /// Note each text passed to a call that holds a space or a capital: a sentence a person may see, or a format's
    /// name, which belongs in the strings crate or the names crate. A test's and the comparer's are passed over.
    fn read_arguments<'a>(&mut self, arguments: impl Iterator<Item = &'a Expr>) {
        if !self.reads_formats {
            return;
        }
        for argument in arguments {
            if let Some(text) = passed_text(argument) {
                let value = text.value();
                if is_worded(&value) {
                    self.found
                        .push((text.span().start().line, format!("{value:?}")));
                }
            }
        }
    }
}

/// The text an argument passes, where it is a text literal or a reference to one.
fn passed_text(argument: &Expr) -> Option<&syn::LitStr> {
    match argument {
        Expr::Lit(ExprLit {
            lit: Lit::Str(text),
            ..
        }) => Some(text),
        Expr::Reference(reference) => passed_text(&reference.expr),
        _ => None,
    }
}

/// Whether a text holds a space or a capital, as a sentence or a format's name does.
fn is_worded(text: &str) -> bool {
    text.chars()
        .any(|character| character == characters::SPACE || character.is_uppercase())
}

/// Every literal a file types in place, each with its line and its literals joined, or why the file cannot be read.
fn typed_in_place(path: &str) -> Result<BTreeMap<usize, Vec<String>>, String> {
    let text = std::fs::read_to_string(path).map_err(|_| format!("{path}: {UNREADABLE}"))?;
    let tree =
        syn::parse_file(&text).map_err(|problem| format!("{path}: {UNPARSED}: {problem}"))?;
    let mut finder = Finder {
        found: Vec::new(),
        reads_formats: !UNSEEN_PLACES.iter().any(|place| path.contains(place)),
        defining: false,
    };
    finder.visit_file(&tree);
    let mut by_line: BTreeMap<usize, Vec<String>> = BTreeMap::new();
    for (line, literal) in finder.found {
        by_line.entry(line).or_default().push(literal);
    }
    Ok(by_line)
}

/// The subtree of the synth and effect parts, and the files of a part's folder that define its own names and texts,
/// as the names and the strings crates do for the rest (.claude/rules/STYLE.md).
const PARTS_FOLDER: &str = "src/backend/src/parts/";
const PART_DEFINING_FILES: [&str; 2] = ["/names.rs", "/texts.rs"];

/// Whether a file is one the check reads: Rust, not built output, and no place where names are defined.
fn is_read(path: &str) -> bool {
    let defines_a_part = path.starts_with(PARTS_FOLDER)
        && PART_DEFINING_FILES.iter().any(|file| path.ends_with(file));
    path.ends_with(RUST_SUFFIX)
        && !path.contains(BUILT)
        && !DEFINING_PLACES.iter().any(|place| path.starts_with(place))
        && !defines_a_part
}

/// What a git command prints.
fn git(arguments: &[&str]) -> String {
    Command::new(GIT)
        .args(arguments)
        .output()
        .map(|output| String::from_utf8_lossy(&output.stdout).to_string())
        .unwrap_or_default()
}

/// The lines the working tree adds to the last commit, by file, and every file git does not track yet, whose every
/// line counts, as None.
fn added_lines() -> BTreeMap<String, Option<BTreeSet<usize>>> {
    let mut lines: BTreeMap<String, Option<BTreeSet<usize>>> = BTreeMap::new();
    let (mut path, mut number) = (None::<String>, 0);
    for line in git(&DIFF_ARGUMENTS).lines() {
        if let Some(file) = line.strip_prefix(ADDED_FILE) {
            path = Some(file.to_string());
        } else if line.starts_with(OTHER_FILE) {
            path = None;
        } else if line.starts_with(HUNK) {
            let start = line
                .split(characters::SPACE)
                .find_map(|part| part.strip_prefix(HUNK_START));
            number = start
                .and_then(|start| start.split(HUNK_COUNT_SEPARATOR).next())
                .and_then(|first| first.parse().ok())
                .unwrap_or(0);
        } else if line.starts_with(ADDED_LINE) {
            if let Some(file) = &path {
                lines
                    .entry(file.clone())
                    .or_insert_with(|| Some(BTreeSet::new()))
                    .get_or_insert_with(BTreeSet::new)
                    .insert(number);
            }
            number += 1;
        }
    }
    for file in git(&UNTRACKED_ARGUMENTS).lines() {
        lines.insert(file.to_string(), None);
    }
    lines
}

/// Report the literals typed in place in the lines chosen, by file, and how many lines report one where every line
/// is read; fail where any does or a file cannot be read.
fn main() -> ExitCode {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let everything = arguments.iter().any(|argument| argument == EVERYTHING);
    let named: Vec<&String> = arguments
        .iter()
        .filter(|argument| *argument != EVERYTHING)
        .collect();
    let chosen: BTreeMap<String, Option<BTreeSet<usize>>> = if everything {
        let mut files = Vec::new();
        every_file(std::path::Path::new(RUST_FOLDER), &mut files);
        files.into_iter().map(|file| (file, None)).collect()
    } else if !named.is_empty() {
        named.into_iter().map(|file| (file.clone(), None)).collect()
    } else {
        added_lines()
    };
    let (mut reported, mut unreadable) = (0, false);
    for (path, lines) in &chosen {
        if !is_read(path) {
            continue;
        }
        match typed_in_place(path) {
            Ok(by_line) => {
                for (line, literals) in by_line {
                    if lines.as_ref().is_none_or(|lines| lines.contains(&line)) {
                        println!(
                            "{path}:{line}: {} {TYPED_IN_PLACE}",
                            literals.join(LITERALS_JOIN)
                        );
                        reported += 1;
                    }
                }
            }
            Err(problem) => {
                eprintln!("{problem}");
                unreadable = true;
            }
        }
    }
    if everything {
        println!("{reported} {COUNTED}");
    }
    if unreadable {
        ExitCode::from(FAILED)
    } else if reported > 0 {
        ExitCode::from(REPORTED)
    } else {
        ExitCode::SUCCESS
    }
}
