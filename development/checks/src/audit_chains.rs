// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The audit of chains: every chain of iterator steps in the program's Rust, counted by what it asks, by what it
//! starts from and by its steps, so that a question asked of one data structure in many places is seen and given a
//! function named for it (.claude/rules/STYLE.md, S6). It also lists each `let` that holds a half-finished chain (S5).
//!
//! Run from the top folder with no arguments. It reads every file of the program and the tools but their tests, prints
//! its lists, and always succeeds: it reports, and refuses nothing.
// Every item another module uses says what its name and signature cannot (.claude/rules/RUST.md).
#![warn(missing_docs)]

use std::collections::BTreeMap;
use std::process::ExitCode;

use llamatron_checks::chains::{chains_of, Chain};
use llamatron_checks::{every_rust_file, FAILED, RUST_SUFFIX, SAMPLES, UNPARSED, UNREADABLE};

/// The folder of a crate's tests, and the tests' own crate, which the audit passes over.
const TESTS_FOLDER: &str = "/tests/";
/// The fewest places a group is listed for, and how many of its places are shown.
const FEWEST_PLACES: usize = 3;
const SHOWN_PLACES: usize = 4;
/// The headings of the lists.
const BY_QUESTION: &str = "The question each chain asks, by its shape";
const BY_START_AND_QUESTION: &str = "Each start with the question asked of it";
const BY_STEPS: &str = "Whole chains, by their steps";
const UNFINISHED: &str = "Each `let` that holds a half-finished chain";
/// What the count of every chain read is a count of.
const CHAINS: &str = "chains read";
/// What joins a start to the question asked of it.
const ASKED: &str = "  ->  ";
/// What stands for a start that has no name, such as a call's result in parentheses.
const UNNAMED_START: &str = "(expression)";

/// The places of the chains, grouped under what each group shares.
type Groups = BTreeMap<String, Vec<String>>;

/// The lists the audit prints.
#[derive(Default)]
struct Audit {
    by_question: Groups,
    by_start_and_question: Groups,
    by_steps: Groups,
    unfinished_lets: Vec<String>,
    chain_count: usize,
}

impl Audit {
    /// Count one chain found at a place.
    fn count(&mut self, chain: &Chain, place: &str) {
        self.chain_count += 1;
        let steps = self.by_steps.entry(chain.step_names()).or_default();
        steps.push(place.to_string());
        let Some(question) = chain.question() else {
            return;
        };
        let start = if chain.start.is_empty() {
            UNNAMED_START
        } else {
            chain.start.as_str()
        };
        let asked_of_start = format!("{start}{ASKED}{question}");
        let by_start = self
            .by_start_and_question
            .entry(asked_of_start)
            .or_default();
        by_start.push(place.to_string());
        self.by_question
            .entry(question)
            .or_default()
            .push(place.to_string());
    }

    /// Read one file's chains into the lists, or say why it could not be read.
    fn read_file(&mut self, path: &str) -> Result<(), String> {
        let text = std::fs::read_to_string(path).map_err(|_| format!("{path}: {UNREADABLE}"))?;
        let tree = syn::parse_file(&text).map_err(|_| format!("{path}: {UNPARSED}"))?;
        let found = chains_of(&tree);
        for chain in &found.chains {
            self.count(chain, &format!("{path}:{}", chain.line));
        }
        for line in found.unfinished_lets {
            self.unfinished_lets.push(format!("{path}:{line}"));
        }
        Ok(())
    }
}

/// Whether the audit reads a file: Rust, and neither a test nor a check's sample.
fn is_audited(path: &str) -> bool {
    path.ends_with(RUST_SUFFIX) && !path.contains(TESTS_FOLDER) && !path.contains(SAMPLES)
}

/// Print one list: its heading, then each group of enough places, the largest first, with some of its places.
fn print_groups(heading: &str, groups: &Groups) {
    println!("{heading}");
    println!();
    let mut ranked: Vec<(&String, &Vec<String>)> = groups.iter().collect();
    ranked.sort_by_key(|(_, places)| std::cmp::Reverse(places.len()));
    for (shared, places) in ranked {
        if places.len() < FEWEST_PLACES {
            continue;
        }
        println!("{:5}  {shared}", places.len());
        for place in places.iter().take(SHOWN_PLACES) {
            println!("           {place}");
        }
    }
    println!();
}

fn main() -> ExitCode {
    let mut audit = Audit::default();
    let mut files = every_rust_file();
    files.sort();
    for path in files.iter().filter(|path| is_audited(path)) {
        if let Err(problem) = audit.read_file(path) {
            eprintln!("{problem}");
            return ExitCode::from(FAILED);
        }
    }
    let count = audit.chain_count;
    println!("{count} {CHAINS}");
    println!();
    print_groups(BY_QUESTION, &audit.by_question);
    print_groups(BY_START_AND_QUESTION, &audit.by_start_and_question);
    print_groups(BY_STEPS, &audit.by_steps);
    println!("{UNFINISHED}");
    println!();
    for place in &audit.unfinished_lets {
        println!("{place}");
    }
    ExitCode::SUCCESS
}
