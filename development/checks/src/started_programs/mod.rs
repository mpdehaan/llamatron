// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The check of a trial before cargo compiles it: it is in a folder of trials, cargo is only to build, run or test it,
//! and none of its own files, in Rust or for the window's page, starts another program.

mod constants;

use std::path::Path;
use std::process::ExitCode;

use proc_macro2::{Delimiter, TokenStream, TokenTree};

use self::constants::{
    CARGO_COMMANDS, CONFIG_OPTION, OWN_PROCESS, OWN_WORDS, PAGE_STARTS, PAGE_SUFFIXES, PROCESS,
    STARTING_LIBRARIES, SYSTEM_CALLS, TRIAL_FOLDERS,
};
use crate::mentions::OWNED;
use crate::{every_file, exit_code, rust_names, SourceReading, RUST_SUFFIX, UNPARSED, UNREADABLE};

const STARTS_ONE: &str =
    "starts another program, which a trial may not: a job for one is a target of make, and the \
    window's browser is started by the shared code of src/ux/tauri/tests/";
const NOT_A_TRIAL: &str =
    "is not in scratch/trials/ or scratch/throwaway/, the folders of the trials";
const NOT_FOR_CARGO: &str =
    "a trial is only built, checked, run or tested by cargo, with no --config";

/// Report what a trial may not do. The arguments are its folder and the words for cargo.
pub fn run(arguments: &[String], report: &mut Vec<String>) -> ExitCode {
    let (folder, words) = arguments
        .split_first()
        .map_or(("", [].as_slice()), |(folder, words)| {
            (folder.as_str(), words)
        });
    if !is_trial_folder(folder) {
        report.push(format!("{folder} {NOT_A_TRIAL}"));
        return exit_code(report, SourceReading::Whole);
    }
    if !is_for_trial(words) {
        report.push(NOT_FOR_CARGO.to_string());
    }
    let mut files = Vec::new();
    every_file(Path::new(folder), &mut files);
    let mut reading = SourceReading::Whole;
    for file in &files {
        match starts_in(file) {
            Ok(lines) => report.extend(own_places(folder, file, &lines)),
            Err(problem) => {
                eprintln!("{file}: {problem}");
                reading = SourceReading::SomeUnreadable;
            }
        }
    }
    exit_code(report, reading)
}

fn is_trial_folder(folder: &str) -> bool {
    let real = |path: &str| std::fs::canonicalize(path).ok();
    let given = real(folder);
    let mut trials = TRIAL_FOLDERS.iter().filter_map(|trials| real(trials));
    given.is_some_and(|given| trials.any(|trials| given.starts_with(&trials) && given != trials))
}

fn is_for_trial(words: &[String]) -> bool {
    let is_known = words
        .first()
        .is_some_and(|word| CARGO_COMMANDS.contains(&word.as_str()));
    let mut options = words.iter().take_while(|word| *word != OWN_WORDS);
    is_known && !options.any(|word| word.starts_with(CONFIG_OPTION))
}

/// The lines of a file that start a program, or why the file cannot be read.
fn starts_in(file: &str) -> Result<Vec<usize>, String> {
    let is_page = PAGE_SUFFIXES.iter().any(|suffix| file.ends_with(suffix));
    let is_manifest = Path::new(file).file_name() == Some(rust_names::MANIFEST.as_ref());
    if !(is_page || is_manifest || file.ends_with(RUST_SUFFIX)) {
        return Ok(Vec::new());
    }
    let text = std::fs::read_to_string(file).map_err(|_| UNREADABLE.to_string())?;
    if is_page {
        return Ok(lines_with(&text, |line| {
            PAGE_STARTS.iter().any(|word| line.contains(word))
        }));
    }
    if is_manifest {
        return Ok(lines_with(&text, has_starting_library));
    }
    let tokens = text
        .parse::<TokenStream>()
        .map_err(|problem| format!("{UNPARSED}: {problem}"))?;
    let mut lines = Vec::new();
    starts_among(tokens, &mut lines);
    Ok(lines)
}

fn lines_with(text: &str, is_found: impl Fn(&str) -> bool) -> Vec<usize> {
    text.lines()
        .enumerate()
        .filter(|(_, line)| is_found(line))
        .map(|(before, _)| before + 1)
        .collect()
}

/// Whether a line of a manifest names a library that starts a program.
fn has_starting_library(line: &str) -> bool {
    let name = |character: char| character.is_ascii_alphanumeric() || "-_".contains(character);
    let mut words = line.split(|character| !name(character));
    words.any(|word| STARTING_LIBRARIES.contains(&word.replace('-', "_").as_str()))
}

/// Add the line of each name among some tokens, those of macros included, that starts a program.
fn starts_among(tokens: TokenStream, lines: &mut Vec<usize>) {
    let tokens: Vec<TokenTree> = tokens.into_iter().collect();
    for (at, token) in tokens.iter().enumerate() {
        match token {
            TokenTree::Group(group) => starts_among(group.stream(), lines),
            TokenTree::Ident(name) if is_start(&name.to_string(), &tokens, at) => {
                lines.push(name.span().start().line);
            }
            _ => {}
        }
    }
}

fn is_start(name: &str, tokens: &[TokenTree], at: usize) -> bool {
    let after = tokens.get(at + 1..).unwrap_or_default();
    let is_method = at > 0 && is_mark(tokens.get(at - 1), '.');
    let is_path = is_mark(after.first(), ':') && is_mark(after.get(1), ':');
    match name {
        PROCESS if is_path => after.get(OWNED.len()..).is_some_and(names_start),
        PROCESS => is_name(after.first(), rust_names::AS),
        _ if STARTING_LIBRARIES.contains(&name) => is_path,
        _ => SYSTEM_CALLS.contains(&name) && !is_method,
    }
}

/// Whether what follows `process::` names more than what starts no program: a name, `*`, or names between braces.
fn names_start(named: &[TokenTree]) -> bool {
    match named.first() {
        Some(TokenTree::Group(group)) if group.delimiter() == Delimiter::Brace => {
            let tokens: Vec<TokenTree> = group.stream().into_iter().collect();
            let mut members = tokens.split(|token| is_mark(Some(token), ','));
            members
                .any(|member| !member.is_empty() && !is_whole_module(member) && names_start(member))
        }
        Some(TokenTree::Ident(name)) => !OWN_PROCESS.contains(&name.to_string().as_str()),
        _ => true,
    }
}

/// Whether a member of an import's braces is `self` alone, whose later uses are read where they are.
fn is_whole_module(member: &[TokenTree]) -> bool {
    member.len() == 1 && is_name(member.first(), rust_names::SELF)
}

fn is_mark(token: Option<&TokenTree>, mark: char) -> bool {
    matches!(token, Some(TokenTree::Punct(punct)) if punct.as_char() == mark)
}

fn is_name(token: Option<&TokenTree>, wanted: &str) -> bool {
    matches!(token, Some(TokenTree::Ident(name)) if name == wanted)
}

/// The places among some lines of a file that are the trial's own. A trial that is a copy of the repository has the
/// program's code too, whose lines are in the same file of the repository that the check runs in.
fn own_places(folder: &str, file: &str, lines: &[usize]) -> Vec<String> {
    let read = |path: &Path| std::fs::read_to_string(path).unwrap_or_default();
    let shared = Path::new(file).strip_prefix(folder).map(read);
    let shared = shared.unwrap_or_default();
    let text = read(Path::new(file));
    let is_own = |line: &&usize| {
        let written = text.lines().nth(**line - 1).unwrap_or_default();
        !shared.lines().any(|shared| shared == written)
    };
    let own = lines.iter().filter(is_own);
    own.map(|line| format!("{file}:{line}: {STARTS_ONE}"))
        .collect()
}
