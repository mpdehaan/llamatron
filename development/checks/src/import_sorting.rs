// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Puts the `use` lines of Rust files in the order the check of import groups asks for (`import_groups`): std's, other
//! crates' and this crate's in blocks with a blank line between them, the names of one module in one line, and each
//! file as rustfmt writes it.

use std::io::Write as _;
use std::ops::Range;
use std::path::Path;
use std::process::{Command, ExitCode, Stdio};

use quote::ToTokens;
use syn::spanned::Spanned;
use syn::{Item, ItemUse, UseTree};

use crate::import_groups::{block_of, held_module, use_items};
use crate::rust_names::RUSTFMT;
use crate::{FAILED, UNPARSED, UNREADABLE};

/// The edition of Rust the crates are written in, as rustfmt is told it.
const EDITION: [&str; 2] = ["--edition", "2021"];
const COMMENT: &str = "//";
const LINE_END: char = '\n';
const COMMENT_BETWEEN: &str =
    "a comment is among its use lines, which a sorted line could not be beside: sort them by hand";

/// Sort the imports of each file named, and report each file that changes.
pub fn run(arguments: &[String], report: &mut Vec<String>) -> ExitCode {
    let mut code = ExitCode::from(if arguments.is_empty() { FAILED } else { 0 });
    for path in arguments {
        match sort_file(Path::new(path)) {
            Ok(true) => report.push(path.clone()),
            Ok(false) => {}
            Err(problem) => {
                eprintln!("{path}: {problem}");
                code = ExitCode::from(FAILED);
            }
        }
    }
    code
}

/// Sort a file's imports; whether that changed it.
fn sort_file(path: &Path) -> Result<bool, String> {
    let text = std::fs::read_to_string(path).map_err(|_| UNREADABLE)?;
    let tree = syn::parse_file(&text).map_err(|problem| format!("{UNPARSED}: {problem}"))?;
    let mut runs = Vec::new();
    sort_runs(&text, &tree.items, &mut runs)?;
    runs.sort_by_key(|(place, _)| std::cmp::Reverse(place.start));
    let mut sorted = text.clone();
    for (place, lines) in runs {
        sorted.replace_range(place, &lines);
    }
    let folder = path.parent().unwrap_or(path);
    let sorted = formatted(&sorted, folder)?;
    let is_changed = sorted != text;
    if is_changed {
        std::fs::write(path, sorted).map_err(|problem| problem.to_string())?;
    }
    Ok(is_changed)
}

/// Each run of `use` lines of a module and of the modules inside it: its place in the text, and its lines sorted.
fn sort_runs(
    text: &str,
    items: &[Item],
    runs: &mut Vec<(Range<usize>, String)>,
) -> Result<(), String> {
    for run in use_items(items) {
        runs.push(sorted_run(text, &run)?);
    }
    for item in items {
        if let Item::Mod(module) = item {
            let inner = module.content.as_ref().map_or(&[][..], |(_, inner)| inner);
            sort_runs(text, inner, runs)?;
        }
    }
    Ok(())
}

/// The place of a run of `use` lines, and its lines in their blocks, those of one module joined; an error where a
/// comment is between them, or inside one that is joined to another.
fn sorted_run(text: &str, run: &[&ItemUse]) -> Result<(Range<usize>, String), String> {
    let mut sorted: Vec<UseText> = Vec::new();
    let mut whole: Option<Range<usize>> = None;
    for used in run {
        let place = place_of(used);
        let between = whole
            .as_ref()
            .map_or("", |whole| &text[whole.end..place.start]);
        if !between.trim().is_empty() {
            return Err(COMMENT_BETWEEN.to_string());
        }
        whole = Some(whole.map_or(place.start, |whole| whole.start)..place.end);
        let line = UseText {
            used: (*used).clone(),
            text: text[place].to_string(),
        };
        match sorted
            .iter_mut()
            .find(|earlier| earlier.has_module_of(used))
        {
            Some(earlier) => earlier.join(&line)?,
            None => sorted.push(line),
        }
    }
    sorted.sort_by_key(|line| block_of(&line.used.tree));
    let mut lines = String::new();
    let mut before = None;
    for line in &sorted {
        let block = block_of(&line.used.tree);
        if before.is_some_and(|before| before != block) {
            lines.push(LINE_END);
        }
        lines.push_str(&line.text);
        lines.push(LINE_END);
        before = Some(block);
    }
    lines.pop();
    Ok((whole.unwrap_or_default(), lines))
}

/// Where a `use` line is in its file, its attributes included.
fn place_of(used: &ItemUse) -> Range<usize> {
    let own = used.span().byte_range();
    let first = used.attrs.first();
    first.map_or(own.start, |attribute| attribute.span().byte_range().start)..own.end
}

/// A `use` line with its text.
struct UseText {
    used: ItemUse,
    text: String,
}

impl UseText {
    /// Whether another line takes its names from the same module, for the same users.
    fn has_module_of(&self, other: &ItemUse) -> bool {
        let module = held_module(&self.used);
        let has_same_users =
            self.used.vis.to_token_stream().to_string() == other.vis.to_token_stream().to_string();
        module.is_some() && module == held_module(other) && has_same_users
    }

    /// Add the names of another line, each name once.
    fn join(&mut self, other: &UseText) -> Result<(), String> {
        if [&self.text, &other.text]
            .iter()
            .any(|text| text.contains(COMMENT))
        {
            return Err(COMMENT_BETWEEN.to_string());
        }
        let named = [&self.used.tree, &other.used.tree].map(names_of).concat();
        let mut names: Vec<UseTree> = Vec::new();
        for name in named {
            let text = name.to_token_stream().to_string();
            if names
                .iter()
                .all(|known| known.to_token_stream().to_string() != text)
            {
                names.push(name);
            }
        }
        let mut tree = &mut self.used.tree;
        while let UseTree::Path(path) = tree {
            tree = &mut path.tree;
        }
        *tree = syn::parse_quote!({ #(#names),* });
        self.text = self.used.to_token_stream().to_string();
        Ok(())
    }
}

/// The names that a `use` line takes from its module.
fn names_of(tree: &UseTree) -> Vec<UseTree> {
    match tree {
        UseTree::Path(path) => names_of(&path.tree),
        UseTree::Group(group) => group.items.iter().cloned().collect(),
        name => vec![name.clone()],
    }
}

/// A file's text as rustfmt writes it with the options that the file's folder has.
fn formatted(text: &str, folder: &Path) -> Result<String, String> {
    let failed = |problem: std::io::Error| format!("{RUSTFMT}: {problem}");
    let mut program = Command::new(RUSTFMT)
        .args(EDITION)
        .current_dir(folder)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(failed)?;
    if let Some(mut input) = program.stdin.take() {
        input.write_all(text.as_bytes()).map_err(failed)?;
    }
    let output = program.wait_with_output().map_err(failed)?;
    if output.status.success() {
        Ok(String::from_utf8_lossy(&output.stdout).into_owned())
    } else {
        Err(String::from_utf8_lossy(&output.stderr).into_owned())
    }
}
