// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The reader of chains finds each chain of iterator steps in a file: what it starts from, the question it asks, how
//! many of its steps do work, and each `let` that holds a half-finished chain. The sample is a file beside the tests.

use llamatron_checks::chains::{chains_of, Chain, FileChains};

/// The sample, by its path in the crate, and what a test says where it cannot be read or parsed.
const SAMPLE: &str = "tests/data/chains_sample.rs";
const SAMPLE_READS: &str = "the sample reads";
/// What the sample's chains start from.
const TABLE: &str = "TENSIONS";
const FIELD: &str = "PEDALS";
const LIST: &str = "WHISTLES";
/// The questions the sample asks of its table and of its field.
const TABLE_QUESTION: &str = "find(| (_ , _) | * _ == _)";
const FIELD_QUESTION: &str = "any(| _ | _ . _ == _)";
/// The line of the sample's `let` that holds a half-finished chain.
const UNFINISHED_LINE: usize = 25;

/// The sample's chains.
fn sample_chains() -> std::io::Result<FileChains> {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(SAMPLE);
    let text = std::fs::read_to_string(path)?;
    let tree = syn::parse_file(&text).map_err(std::io::Error::other)?;
    Ok(chains_of(&tree))
}

/// The question asked of a start in some chains.
fn question_of(found: &FileChains, start: &str) -> Option<String> {
    let chain: &Chain = found.chains.iter().find(|chain| chain.start == start)?;
    chain.question()
}

#[test]
fn a_lookup_in_a_table_is_read_with_its_start_and_its_question() {
    let found = sample_chains().expect(SAMPLE_READS);
    let question = question_of(&found, TABLE);
    assert_eq!(question.as_deref(), Some(TABLE_QUESTION));
}

#[test]
fn a_search_of_a_table_reached_by_a_path_is_named_for_the_table() {
    let found = sample_chains().expect(SAMPLE_READS);
    let question = question_of(&found, FIELD);
    assert_eq!(question.as_deref(), Some(FIELD_QUESTION));
}

#[test]
fn only_the_steps_given_a_closure_count_as_working_steps() {
    let found = sample_chains().expect(SAMPLE_READS);
    let from_list = found.chains.iter().find(|chain| chain.start == LIST);
    let working = from_list.map(Chain::working_step_count);
    assert_eq!(working, Some(1));
}

#[test]
fn a_let_holding_a_half_finished_chain_is_found_and_a_finished_one_is_not() {
    let found = sample_chains().expect(SAMPLE_READS);
    assert_eq!(found.unfinished_lets, vec![UNFINISHED_LINE]);
}
