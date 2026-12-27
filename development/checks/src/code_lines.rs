// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The lines of code of each crate at two commits, program and tests apart: the lines of its Rust, TypeScript and
//! style sheets that are neither blank nor a comment, generated files left out.

use std::collections::{BTreeMap, BTreeSet};
use std::ops::{AddAssign, RangeInclusive};
use std::process::ExitCode;

use syn::spanned::Spanned;
use syn::visit::{self, Visit};

use crate::changed_lines::git;
use crate::rust_names::{GREP, MANIFEST};
use crate::test_modules::TestModules;
use crate::{
    is_test_file, is_testing_item, item_attributes, FAILED, RUST_FOLDERS, RUST_SUFFIX, UNPARSED,
};

/// The files counted, by their endings, and the folder of the generated ones, which are not.
const COUNTED: [&str; 4] = [RUST_SUFFIX, ".ts", ".tsx", ".css"];
const GENERATED: &str = "/generated/";
/// What git lists every line of a commit's files with, and the mark it writes between a file's path and a line.
const LIST_LINES: [&str; 5] = [GREP, "-I", "-z", "-e", ""];
const PATH_END: char = '\0';
/// The line by which a manifest declares a crate, which the workspace's own does not.
const PACKAGE: &str = "[package]";
/// How a comment starts and ends that takes one line, or several.
const LINE_COMMENT: &str = "//";
const BLOCK_COMMENT: [&str; 2] = ["/*", "*/"];
/// The names of the rows that are no crate's: the files outside every crate, and the sum.
const NO_CRATE: &str = "no crate";
const EVERY_CRATE: &str = "all crates";
/// How many commits are compared: the one before and the one after.
const COMMITS: usize = 2;
/// The two lines over the counts.
const COLUMNS: [&str; 2] = [
    "                              program                       tests",
    "crate                          before    after   change    before    after   change",
];

/// The lines of code of a crate that are the program's, and those that are its tests'.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct CodeLines {
    program: usize,
    tests: usize,
}

impl AddAssign for CodeLines {
    fn add_assign(&mut self, more: CodeLines) {
        self.program += more.program;
        self.tests += more.tests;
    }
}

/// Report the lines of code of each crate at the two commits given, and of all crates together.
pub fn run(arguments: &[String], report: &mut Vec<String>) -> ExitCode {
    let [before, after] = arguments else {
        return ExitCode::from(FAILED);
    };
    let counted = lines_at(before).and_then(|before| Ok((before, lines_at(after)?)));
    match counted {
        Ok((before, after)) => {
            report.extend(table(&before, &after));
            ExitCode::SUCCESS
        }
        Err(problem) => {
            eprintln!("{problem}");
            ExitCode::from(FAILED)
        }
    }
}

/// The lines of code of each crate at a commit, by the crate's folder.
fn lines_at(commit: &str) -> Result<BTreeMap<String, CodeLines>, String> {
    let files = RUST_FOLDERS
        .iter()
        .flat_map(|folder| COUNTED.map(|ending| format!("{folder}/*{ending}")));
    let manifests = RUST_FOLDERS.map(|folder| format!("{folder}/*/{MANIFEST}"));
    let files: Vec<String> = files.chain(manifests).collect();
    let mut command = [&LIST_LINES[..], &[commit, "--"]].concat();
    command.extend(files.iter().map(String::as_str));
    count_lines(&files_in(&git(&command)?, commit))
}

/// The files of a commit with the lines of each, by their paths, from git's list of every line.
fn files_in<'list>(listed: &'list str, commit: &str) -> BTreeMap<&'list str, Vec<&'list str>> {
    let mut files: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for entry in listed.lines() {
        if let Some((path, line)) = entry.split_once(PATH_END) {
            let path = path.strip_prefix(commit).unwrap_or(path);
            files.entry(&path[1..]).or_default().push(line);
        }
    }
    files.retain(|path, _| !path.contains(GENERATED));
    files
}

/// The lines of code of each crate among some files.
fn count_lines(files: &BTreeMap<&str, Vec<&str>>) -> Result<BTreeMap<String, CodeLines>, String> {
    let is_package = |lines: &Vec<&str>| lines.contains(&PACKAGE);
    let crates: Vec<&str> = files
        .iter()
        .filter(|(_, lines)| is_package(lines))
        .filter_map(|(path, _)| path.strip_suffix(MANIFEST))
        .collect();
    let mut trees = Vec::new();
    for (path, lines) in files {
        if path.ends_with(RUST_SUFFIX) && !is_test_file(path) {
            let tree = syn::parse_file(&lines.join("\n"));
            trees.push((
                *path,
                tree.map_err(|problem| format!("{path}: {UNPARSED}: {problem}"))?,
            ));
        }
    }
    let modules = TestModules::from_files(&trees);
    let mut test_items: BTreeMap<&str, TestItems> = BTreeMap::new();
    for (path, tree) in &trees {
        test_items.entry(path).or_default().visit_file(tree);
    }
    let mut counted = BTreeMap::new();
    for (path, lines) in files.iter().filter(|(path, _)| !path.ends_with(MANIFEST)) {
        let is_test = is_test_file(path) || modules.has_file(path);
        let items = test_items.get(path);
        let has_test = |line: usize| items.is_some_and(|items| items.has_line(line));
        let code = code_lines(lines);
        let tests = code
            .iter()
            .filter(|line| is_test || has_test(**line))
            .count();
        let own = crates.iter().filter(|folder| path.starts_with(**folder));
        let own = own.max_by_key(|folder| folder.len());
        let name = own.map_or(NO_CRATE, |folder| folder.trim_end_matches('/'));
        *counted.entry(name.to_string()).or_default() += CodeLines {
            program: code.len() - tests,
            tests,
        };
    }
    Ok(counted)
}

/// The numbers of the lines that are neither blank nor a comment, counted from 1.
fn code_lines(lines: &[&str]) -> Vec<usize> {
    let [start, end] = BLOCK_COMMENT;
    let mut code = Vec::new();
    let mut is_in_comment = false;
    for (place, line) in lines.iter().enumerate() {
        let line = line.trim();
        if is_in_comment || line.starts_with(start) {
            is_in_comment = !line.contains(end);
        } else if !line.is_empty() && !line.starts_with(LINE_COMMENT) {
            code.push(place + 1);
        }
    }
    code
}

/// The lines that a program file's items for the tests take, each item's from its first attribute to its end.
#[derive(Default)]
struct TestItems {
    lines: Vec<RangeInclusive<usize>>,
}

impl TestItems {
    fn has_line(&self, line: usize) -> bool {
        self.lines.iter().any(|lines| lines.contains(&line))
    }

    /// Add an item where its attributes build it for the tests; whether they do.
    fn add(&mut self, attributes: &[syn::Attribute], item: &impl Spanned) -> bool {
        let first = attributes.first().map(|attribute| attribute.span().start());
        let Some(first) = first.filter(|_| is_testing_item(attributes)) else {
            return false;
        };
        self.lines.push(first.line..=item.span().end().line);
        true
    }
}

impl<'tree> Visit<'tree> for TestItems {
    fn visit_item(&mut self, item: &'tree syn::Item) {
        if !self.add(item_attributes(item), item) {
            visit::visit_item(self, item);
        }
    }

    fn visit_impl_item_fn(&mut self, function: &'tree syn::ImplItemFn) {
        self.add(&function.attrs, function);
    }
}

/// The counts of each crate at two commits and how far they moved, a line a crate, then of all crates.
fn table(before: &BTreeMap<String, CodeLines>, after: &BTreeMap<String, CodeLines>) -> Vec<String> {
    let mut lines = COLUMNS.map(str::to_string).to_vec();
    let mut sums = [CodeLines::default(); COMMITS];
    let crates: BTreeSet<&String> = before.keys().chain(after.keys()).collect();
    for name in crates {
        let counts = [before, after].map(|counted| counted.get(name).copied().unwrap_or_default());
        for (sum, count) in sums.iter_mut().zip(counts) {
            *sum += count;
        }
        lines.push(row(name, counts));
    }
    lines.push(row(EVERY_CRATE, sums));
    lines
}

fn row(name: &str, [before, after]: [CodeLines; COMMITS]) -> String {
    let counts = [(before.program, after.program), (before.tests, after.tests)];
    let [program, tests] = counts.map(|(before, after)| {
        let change = after as i64 - before as i64;
        format!("{before:9}{after:9}{change:+9}")
    });
    format!("{name:28}{program}{tests}")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// git's list of the lines of the commit "c": a program file with a comment, a function for the tests and a module
    /// of tests, beside a file only tests use.
    const LISTED: &str = "c:src/a/Cargo.toml\0[package]
c:src/a/src/lib.rs\0//! A crate.
c:src/a/src/lib.rs\0
c:src/a/src/lib.rs\0#[cfg(test)]
c:src/a/src/lib.rs\0mod sketch;
c:src/a/src/lib.rs\0/* A comment
c:src/a/src/lib.rs\0of two lines. */
c:src/a/src/lib.rs\0fn shown() {}
c:src/a/src/lib.rs\0#[cfg(test)]
c:src/a/src/lib.rs\0mod tests {
c:src/a/src/lib.rs\0    // A test.
c:src/a/src/lib.rs\0}
c:src/a/src/sketch.rs\0fn sketch() {}
c:src/a/web/generated/types.ts\0type Generated = 1;
c:src/a/web/page.ts\0const page = 1;";

    #[test]
    fn a_crates_lines_are_counted_without_comments_its_tests_apart_from_its_program() {
        let commit = "c";
        let counted = count_lines(&files_in(LISTED, commit)).expect("the files parse");
        let (program, tests) = (2, 6);
        let lines = CodeLines { program, tests };
        assert_eq!(counted, BTreeMap::from([("src/a".to_string(), lines)]));
    }
}
