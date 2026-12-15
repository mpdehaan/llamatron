// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The reader of chains finds each `let` in a file that holds a half-finished chain. The sample is a file beside the
//! tests.

use llamatron_checks::chains::FileChains;
use syn::visit::Visit as _;

/// The sample, by its path in the crate, and what a test says where it cannot be read or parsed.
const SAMPLE: &str = "tests/data/chains_sample.rs";
const SAMPLE_READS: &str = "the sample reads";
/// The line of the sample's `let` that holds a half-finished chain.
const UNFINISHED_LINE: usize = 25;

/// The sample's chains.
fn sample_chains() -> std::io::Result<FileChains> {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(SAMPLE);
    let text = std::fs::read_to_string(path)?;
    let tree = syn::parse_file(&text).map_err(std::io::Error::other)?;
    let mut found = FileChains::default();
    found.visit_file(&tree);
    Ok(found)
}

#[test]
fn a_let_holding_a_half_finished_chain_is_found_and_a_finished_one_is_not() {
    let found = sample_chains().expect(SAMPLE_READS);
    assert_eq!(found.unfinished_lets, vec![UNFINISHED_LINE]);
}
