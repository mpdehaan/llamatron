// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The check of named values' reader of Rust (.claude/core/CODE.md, "Values and texts"): each file named on the command
//! line is parsed into its syntax tree, and every literal typed in place is printed, one a line, as `path:line:
//! literal`. A number other than 0 and 1, and a text that is a name (lowercase words joined by underscores, such as
//! `osc2_pitch`), and a single character that is no punctuation, are typed in place unless they are a 2 or a half that
//! multiplies or divides, or stand where a value is given its name: a number or a character inside a constant or a
//! static, as the whole value of a `let` in a test (a plain value, or a tuple or list of them; a test file, a module
//! built for tests or a `#[test]` function), or in an attribute. A repeated
//! value's length is read even where a `let` names the value, such as the 3 of `[0; 3]`, since the name does not say
//! what the length counts. A name is given its name only where constants are given, a crate's `constants/` folder or an
//! owner's `constants.rs`, so a constant elsewhere that retypes one is reported; a text constant (`MSG_`) holds a text
//! a person reads, never a name, and is passed over. A macro's tokens are read as the expressions they hold. Its format
//! is a text a person may see or a name the program makes, and is reported where it holds a word, which belongs in a
//! template of the strings crate or a constants folder; a test's, a panic's and the comparer's formats are passed over,
//! since no person sees them in the program. A text passed to a function or a method that holds a space or a capital, a
//! sentence or a format's name, is reported too, outside the tests and the comparer, but for an `expect`'s, which is a
//! bug's report.
//!
//! Run with no arguments, it reads the lines of `src/` the working tree adds to the last commit, and every line of a
//! file git does not track yet, so that nothing new breaks the rule while older lines are cleaned; with `--everything`
//! it reads every line of `src/`; with files named, every line of each. It fails where it reports anything. The places
//! where names are defined, the program's shown texts and the generated tables are passed over.

use std::collections::{BTreeMap, BTreeSet};
use std::process::ExitCode;

use proc_macro2::Span;
use syn::punctuated::Punctuated;
use syn::visit::{self, Visit};
use syn::{BinOp, Expr, ExprLit, Lit, Local, Macro, Token};

use crate::{
    added_lines, every_rust_file, is_test_file, is_test_only, read_tree, rust_names, BUILT, FAILED,
    REPORTED, RUST_SUFFIX,
};

/// The numbers that need no name, in their plain sense.
const PLAIN_NUMBERS: [&str; 4] = ["0", "1", "0.0", "1.0"];
/// The numbers written as they are where they multiply or divide: doubling and halving say all there is to say.
const SCALING_NUMBERS: [&str; 3] = ["2", "2.0", "0.5"];
/// The separator between words of a name.
const WORD_JOINER: char = '_';
/// The macros whose first argument is a format, shown text the check passes over, and those whose format follows a
/// first argument of their own, such as the condition of `assert!` or the writer of `write!`.
const FORMAT_FIRST: [&str; 9] = [
    rust_names::FORMAT,
    rust_names::PRINT,
    rust_names::PRINTLN,
    rust_names::EPRINT,
    rust_names::EPRINTLN,
    rust_names::PANIC,
    rust_names::UNREACHABLE,
    rust_names::TODO,
    rust_names::UNIMPLEMENTED,
];
const FORMAT_SECOND: [&str; 4] = [
    rust_names::ASSERT,
    rust_names::DEBUG_ASSERT,
    rust_names::WRITE,
    rust_names::WRITELN,
];
const FORMAT_THIRD: [&str; 4] = [
    rust_names::ASSERT_EQ,
    rust_names::ASSERT_NE,
    rust_names::DEBUG_ASSERT_EQ,
    rust_names::DEBUG_ASSERT_NE,
];
/// Where a format stands among a macro's arguments: first, second or third.
const FIRST_PLACE: usize = 0;
const SECOND_PLACE: usize = 1;
const THIRD_PLACE: usize = 2;
/// The comma between the literals one line types in place.
const LITERALS_JOIN: &str = ", ";
const TYPED_IN_PLACE: &str = "typed in place: name it (CLAUDE.md)";
const COUNTED: &str = "lines type a value in place";
/// The flag that reads every line, the folder read, a Rust file's suffix, built output, and the places where names
/// are defined or shown text lives, never read.
const EVERYTHING: &str = "--everything";

/// A folder of constants, a crate's or an owner's, and an owner's own file of constants (.claude/core/CODE.md, "Values
/// and texts").
const CONSTANTS_FOLDER: &str = "/constants/";
const CONSTANTS_FILE: &str = "/constants.rs";
const DEFINING_PLACES: [&str; 12] = [
    "src/midi/",
    "src/document/src/testing/test_names.rs",
    "src/tests/support/test_names.rs",
    "development/checks/src/rust_names.rs",
    "development/helper/src/workspace.rs",
    "src/strings/src/text/",
    "src/model/src/objects/song/genres.rs",
    "src/model/src/objects/pattern/rows.rs",
    "src/model/src/objects/generators/registry.rs",
    "src/model/src/fundamentals/tables/",
    "src/model/src/values/tables/",
    "development/checks/tests/data/",
];

/// The macros whose format is a text a person may see or a name the program makes, which holds no word typed in place;
/// the failure messages of `panic!` and the asserts are a test's or a bug's report, and are passed over.
const TEXT_MACROS: [&str; 7] = [
    rust_names::FORMAT,
    rust_names::PRINT,
    rust_names::PRINTLN,
    rust_names::EPRINT,
    rust_names::EPRINTLN,
    rust_names::WRITE,
    rust_names::WRITELN,
];
/// The places whose formats are no text a person sees: the tests, and the helper's printouts of what a step made.
const UNSEEN_PLACES: [&str; 3] = ["/tests/", "/tests.rs", "development/helper/"];
/// The methods whose text is a bug's report, as a panic's is: what a value always holds, when it does not.
const BUG_REPORTS: [&str; 2] = [rust_names::EXPECT, rust_names::EXPECT_ERR];
/// The fewest letters in a row that make a word in a format, past its fields.
const FEWEST_LETTERS: usize = 2;
/// What the check prints for a format holding words.
const FORMAT_SHOWN: &str = rust_names::FORMAT;

/// Whether a format holds a word outside its fields, such as the "no pattern called" of "no pattern called ({name})".
fn has_words(format: &str) -> bool {
    let mut outside = String::new();
    let mut depth = 0;
    for character in format.chars() {
        match character {
            '{' => depth += 1,
            '}' => depth = (depth - 1).max(0),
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
        // A character with a meaning, such as a digit or a mark drawn, is named as a number is; a punctuation
        // character or a space in quotes already says what it is.
        Lit::Char(character) => {
            let value = character.value();
            let says_itself = value.is_ascii_punctuation() || value == ' ';
            (!says_itself).then(|| format!("{value:?}"))
        }
        _ => None,
    }
}

/// Whether an expression is one of the numbers written as they are where they multiply or divide, negated or not,
/// such as the `-2.0` of `-2.0 * cosine`.
fn is_scaling_number(expression: &Expr) -> bool {
    if let Expr::Unary(negated) = expression {
        return matches!(negated.op, syn::UnOp::Neg(_)) && is_scaling_number(&negated.expr);
    }
    let Expr::Lit(ExprLit { lit, .. }) = expression else {
        return false;
    };
    match lit {
        Lit::Int(number) => SCALING_NUMBERS.contains(&number.base10_digits()),
        Lit::Float(number) => SCALING_NUMBERS.contains(&number.base10_digits()),
        _ => false,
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

/// How the name of a constant holding a text a person reads begins: its value is that text, even one word in lower case,
/// wherever its component keeps it.
const TEXT_PREFIX: &str = "MSG_";

/// Whether a constant or a static holds a text a person reads.
fn names_a_text(name: &syn::Ident) -> bool {
    name.to_string().starts_with(TEXT_PREFIX)
}

/// The literals of a file typed in place, each with its line.
struct LiteralFinder {
    found: Vec<(usize, String)>,
    /// Whether the formats read are texts a person may see, which they are not in a test or the comparer.
    reads_formats: bool,
    /// Whether the literals read are a constant's or a static's value, which gives its numbers their names but may not
    /// retype a name, every name being defined once in a constants folder.
    defining: bool,
    /// Whether the code read is a test's, where a `let` names a plain value.
    in_tests: bool,
}

impl LiteralFinder {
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
        if name == rust_names::MATCHES {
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
        if name == rust_names::VEC {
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

impl<'tree> Visit<'tree> for LiteralFinder {
    /// A literal in an expression.
    fn visit_expr_lit(&mut self, literal: &'tree ExprLit) {
        self.note(&literal.lit, literal.lit.span());
    }

    /// A multiplication or a division, where a 2 or a half is written as it is; every other operand is read.
    fn visit_expr_binary(&mut self, binary: &'tree syn::ExprBinary) {
        let scales = matches!(
            binary.op,
            BinOp::Mul(_) | BinOp::Div(_) | BinOp::MulAssign(_) | BinOp::DivAssign(_)
        );
        for side in [&binary.left, &binary.right] {
            if !(scales && is_scaling_number(side)) {
                self.visit_expr(side);
            }
        }
    }

    fn visit_item_const(&mut self, constant: &'tree syn::ItemConst) {
        if !names_a_text(&constant.ident) {
            self.read_definition(&constant.expr);
        }
    }

    /// A static gives its numbers their names, as a constant does.
    fn visit_item_static(&mut self, static_item: &'tree syn::ItemStatic) {
        if !names_a_text(&static_item.ident) {
            self.read_definition(&static_item.expr);
        }
    }

    /// An associated constant, inside an `impl`, gives its number its name too.
    fn visit_impl_item_const(&mut self, constant: &'tree syn::ImplItemConst) {
        self.read_definition(&constant.expr);
    }

    /// A module of tests holds no text a person sees, and a module of a test's made-up names is where they are named.
    fn visit_item_mod(&mut self, module: &'tree syn::ItemMod) {
        if module.ident == rust_names::TEST_NAMES {
            return;
        }
        let is_test = is_test_only(&module.attrs);
        let (was_reading, was_in_tests) = (self.reads_formats, self.in_tests);
        self.reads_formats = was_reading && !is_test;
        self.in_tests = was_in_tests || is_test;
        visit::visit_item_mod(self, module);
        (self.reads_formats, self.in_tests) = (was_reading, was_in_tests);
    }

    /// A test function, or one built for tests only, names its plain values by `let`.
    fn visit_item_fn(&mut self, function: &'tree syn::ItemFn) {
        let was_in_tests = self.in_tests;
        self.in_tests = was_in_tests || is_test_function(&function.attrs);
        visit::visit_item_fn(self, function);
        self.in_tests = was_in_tests;
    }

    /// A method built for tests only names its plain values by `let`, as a test does.
    fn visit_impl_item_fn(&mut self, function: &'tree syn::ImplItemFn) {
        let was_in_tests = self.in_tests;
        self.in_tests = was_in_tests || is_test_function(&function.attrs);
        visit::visit_impl_item_fn(self, function);
        self.in_tests = was_in_tests;
    }

    /// An attribute's literals configure the compiler, and are passed over.
    fn visit_attribute(&mut self, _attribute: &'tree syn::Attribute) {}

    /// A `let` in a test whose whole value is plain gives it a name; any other's value is read.
    fn visit_local(&mut self, local: &'tree Local) {
        if let Some(init) = &local.init {
            if self.in_tests && is_plain(&init.expr) && init.diverge.is_none() {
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

impl LiteralFinder {
    /// Note each text passed to a call that holds a space or a capital: a sentence a person may see, or a format's
    /// name, which belongs in the strings crate or a constants folder. A test's and the comparer's are passed over.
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

/// Whether a function is a test, or built for tests only.
fn is_test_function(attributes: &[syn::Attribute]) -> bool {
    is_test_only(attributes)
        || attributes
            .iter()
            .any(|attribute| attribute.path().is_ident(rust_names::TEST))
}

/// Whether a text holds a space or a capital, as a sentence or a format's name does.
fn is_worded(text: &str) -> bool {
    text.chars()
        .any(|character| character == ' ' || character.is_uppercase())
}

/// Every literal a file types in place, each with its line and its literals joined, or why the file cannot be read.
fn typed_in_place(path: &str) -> Result<BTreeMap<usize, Vec<String>>, String> {
    let tree = read_tree(path)?;
    let mut finder = LiteralFinder {
        found: Vec::new(),
        reads_formats: !UNSEEN_PLACES.iter().any(|place| path.contains(place)),
        defining: false,
        in_tests: is_test_file(path),
    };
    finder.visit_file(&tree);
    let mut by_line: BTreeMap<usize, Vec<String>> = BTreeMap::new();
    for (line, literal) in finder.found {
        by_line.entry(line).or_default().push(literal);
    }
    Ok(by_line)
}

/// The subtree of the synth and effect parts, and the files of a part's folder that define its own constants and
/// messages, as the constants folders and the strings crate do for the rest (CLAUDE.md).
const PARTS_FOLDER: &str = "src/synthesis/src/";
const PART_DEFINING_FILES: [&str; 2] = ["/constants.rs", "/text.rs"];

/// Whether a file gives constants beside what owns them: a `constants/` folder, a crate's or an owner's, or an
/// owner's own `constants.rs`.
fn is_constants_file(path: &str) -> bool {
    path.contains(CONSTANTS_FOLDER) || path.ends_with(CONSTANTS_FILE)
}

/// Whether a file is one the check reads: Rust, not built output, and no place where names are defined.
fn is_read(path: &str) -> bool {
    let defines_a_part = path.starts_with(PARTS_FOLDER)
        && PART_DEFINING_FILES.iter().any(|file| path.ends_with(file));
    path.ends_with(RUST_SUFFIX)
        && !path.contains(BUILT)
        && !DEFINING_PLACES.iter().any(|place| path.starts_with(place))
        && !is_constants_file(path)
        && !defines_a_part
}

/// Report the literals typed in place in a file's chosen lines, every line where none is chosen, and count the lines
/// reported; or why the file cannot be read.
fn report_file(
    path: &str,
    chosen: Option<&BTreeSet<usize>>,
    report: &mut Vec<String>,
) -> Result<usize, String> {
    let mut reported = 0;
    for (line, literals) in typed_in_place(path)? {
        if chosen.is_some_and(|lines| !lines.contains(&line)) {
            continue;
        }
        let joined = literals.join(LITERALS_JOIN);
        report.push(format!("{path}:{line}: {joined} {TYPED_IN_PLACE}"));
        reported += 1;
    }
    Ok(reported)
}

/// Report the literals typed in place in the lines chosen, by file, and how many lines report one where every line
/// is read; fail where any does or a file cannot be read.
pub fn run(arguments: &[String], report: &mut Vec<String>) -> ExitCode {
    let everything = arguments.iter().any(|argument| argument == EVERYTHING);
    let named: Vec<&String> = arguments
        .iter()
        .filter(|argument| *argument != EVERYTHING)
        .collect();
    let chosen: BTreeMap<String, Option<BTreeSet<usize>>> = if everything {
        let files = every_rust_file();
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
        match report_file(path, lines.as_ref(), report) {
            Ok(count) => reported += count,
            Err(problem) => {
                eprintln!("{problem}");
                unreadable = true;
            }
        }
    }
    if everything {
        report.push(format!("{reported} {COUNTED}"));
    }
    if unreadable {
        ExitCode::from(FAILED)
    } else if reported > 0 {
        ExitCode::from(REPORTED)
    } else {
        ExitCode::SUCCESS
    }
}
