// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The list of dead code reads a code index as rust-analyzer writes it: of its sample, it lists an item nothing uses and
//! one only a `#[cfg(test)]` module reaches, leaves out one the program uses, and lists a trait's item and an error's
//! variant that `?` converts to apart; it fails
//! where an item nothing uses is kept by no table, and passes what only tests reach and what it lists apart.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use llamatron_checks::dead_code::run;
use llamatron_checks::REPORTED;

/// The sample's folder, beside the tests, and its file within it.
const SAMPLE_FOLDER: &str = "tests/data/dead_code";
const SAMPLE_FILE: &str = "sample.rs";
/// The fields of SCIP's schema the index is written with, and the role of a definition.
const INDEX_METADATA: u64 = 1;
const INDEX_DOCUMENT: u64 = 2;
const PROJECT_ROOT: u64 = 3;
const DOCUMENT_PATH: u64 = 1;
const DOCUMENT_OCCURRENCE: u64 = 2;
const OCCURRENCE_RANGE: u64 = 1;
const OCCURRENCE_SYMBOL: u64 = 2;
const OCCURRENCE_ROLES: u64 = 3;
const DEFINITION: u64 = 1;
const USE: u64 = 0;
/// The sample's lines: the root of its program, its items' definitions, and the calls that use two of them.
const ROOT_LINE: u64 = 1;
const UNUSED_LINE: u64 = 5;
const TESTS_ONLY_LINE: u64 = 6;
const USED_LINE: u64 = 7;
const CALLER_LINE: u64 = 8;
const CALL_LINE: u64 = 9;
const TRAIT_LINE: u64 = 11;
const TRAIT_ITEM_LINE: u64 = 12;
const TEST_CALL_LINE: u64 = 17;
const CONVERTED_LINE: u64 = 21;
const WIRE_BYTES: u64 = 2;
const KEY_SHIFT: u64 = 3;
const LOW_BITS: u64 = 0x7f;
const MORE_BYTES: u8 = 0x80;
const BITS_A_BYTE: u64 = 7;

/// A number as protocol buffers write it, seven bits a byte, its lowest byte first.
fn push_number(bytes: &mut Vec<u8>, mut number: u64) {
    while number > LOW_BITS {
        bytes.push((number & LOW_BITS).to_le_bytes()[0] | MORE_BYTES);
        number >>= BITS_A_BYTE;
    }
    bytes.push(number.to_le_bytes()[0]);
}

fn push_field(bytes: &mut Vec<u8>, field: u64, value: &[u8]) {
    push_number(bytes, field << KEY_SHIFT | WIRE_BYTES);
    push_number(bytes, value.len() as u64);
    bytes.extend_from_slice(value);
}

/// An occurrence of a symbol on a line counted from 1, defining it or using it.
fn occurrence(name: &str, line: u64, roles: u64) -> Vec<u8> {
    let mut range = Vec::new();
    push_number(&mut range, line - 1);
    let mut bytes = Vec::new();
    push_field(&mut bytes, OCCURRENCE_RANGE, &range);
    push_field(
        &mut bytes,
        OCCURRENCE_SYMBOL,
        format!("rust-analyzer cargo sample 0.1.0 {name}").as_bytes(),
    );
    push_number(&mut bytes, OCCURRENCE_ROLES << KEY_SHIFT);
    push_number(&mut bytes, roles);
    bytes
}

/// The occurrences of the sample's items that pass the list: the root of the program it is in, the trait's and an
/// error's variant that `?` converts to, listed apart, and one only tests reach.
fn passing_occurrences() -> Vec<Vec<u8>> {
    vec![
        occurrence("bin/sample/", ROOT_LINE, DEFINITION),
        occurrence("used_by_tests().", TESTS_ONLY_LINE, DEFINITION),
        occurrence("Shape#", TRAIT_LINE, DEFINITION),
        occurrence("Shape#area().", TRAIT_ITEM_LINE, DEFINITION),
        occurrence("used_by_tests().", TEST_CALL_LINE, USE),
        occurrence("SampleError#Converted#", CONVERTED_LINE, DEFINITION),
    ]
}

/// The sample's whole index: its items' definitions, and the two uses it holds.
fn every_occurrence() -> Vec<Vec<u8>> {
    let mut occurrences = vec![
        occurrence("unused().", UNUSED_LINE, DEFINITION),
        occurrence("used().", USED_LINE, DEFINITION),
        occurrence("caller().", CALLER_LINE, DEFINITION),
        occurrence("used().", CALL_LINE, USE),
    ];
    occurrences.extend(passing_occurrences());
    occurrences
}

/// An index of the sample holding the occurrences given.
fn sample_index(root: &Path, occurrences: &[Vec<u8>]) -> Vec<u8> {
    let mut document = Vec::new();
    push_field(&mut document, DOCUMENT_PATH, SAMPLE_FILE.as_bytes());
    for found in occurrences {
        push_field(&mut document, DOCUMENT_OCCURRENCE, found);
    }
    let mut metadata = Vec::new();
    push_field(
        &mut metadata,
        PROJECT_ROOT,
        format!("file://{}", root.display()).as_bytes(),
    );
    let mut index = Vec::new();
    push_field(&mut index, INDEX_METADATA, &metadata);
    push_field(&mut index, INDEX_DOCUMENT, &document);
    index
}

/// The folder the sample's index is made of.
#[cfg(test)]
fn sample_root() -> PathBuf {
    std::env::current_dir().unwrap().join(SAMPLE_FOLDER)
}

/// The list's report of an index, written under a name, and how it ends.
#[cfg(test)]
fn listed_of(index: &[u8], name: &str) -> (Vec<String>, ExitCode) {
    let file = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    std::fs::write(&file, index).unwrap();
    let mut report = Vec::new();
    let code = run(&[file.display().to_string()], &mut report);
    (report, code)
}

/// An index that defines nothing, one that breaks off, and one made of another folder fail the list, each of which
/// would else list nothing and pass.
#[test]
fn an_index_that_says_nothing_of_the_repository_fails_the_list() {
    let whole = sample_index(&sample_root(), &passing_occurrences());
    let without_uses = sample_index(&sample_root(), &[]);
    let of_another_folder = sample_index(Path::new("/elsewhere"), &every_occurrence());
    let cut_short = &whole[..whole.len() - 1];
    for index in [&[], cut_short, &without_uses, &of_another_folder] {
        let (report, code) = listed_of(index, "dead_code_unusable.scip");
        assert_ne!(code, ExitCode::SUCCESS, "{report:?}");
    }
}

/// An item nothing uses fails the list, and with it the item only it calls.
#[test]
fn an_item_nothing_uses_or_only_tests_reach_is_listed_and_a_traits_item_apart() {
    let index = sample_index(&sample_root(), &every_occurrence());
    let (report, code) = listed_of(&index, "dead_code_sample.scip");
    assert_eq!(code, ExitCode::from(REPORTED));
    let listed = |line: u64| {
        let place = format!("{SAMPLE_FOLDER}/{SAMPLE_FILE}:{line}:");
        report.iter().find(|said| said.starts_with(&place)).cloned()
    };
    assert!(listed(UNUSED_LINE).unwrap().contains("nothing uses it"));
    assert!(listed(TESTS_ONLY_LINE)
        .unwrap()
        .contains("only tests reach it"));
    assert_eq!(listed(USED_LINE), None);
    assert!(listed(CALLER_LINE).unwrap().ends_with("nothing uses it"));
    assert!(listed(TRAIT_ITEM_LINE).unwrap().contains("a trait's item"));
    assert!(listed(CONVERTED_LINE).unwrap().contains("a conversion"));
    assert!(listed(ROOT_LINE).unwrap().contains("an entry point"));
}

/// An item only tests reach, and a trait's item listed apart, are listed and pass.
#[test]
fn what_only_tests_reach_and_what_is_listed_apart_pass_the_list() {
    let index = sample_index(&sample_root(), &passing_occurrences());
    let (report, code) = listed_of(&index, "dead_code_passing.scip");
    assert_eq!(code, ExitCode::SUCCESS);
    let tests_only = format!("{SAMPLE_FOLDER}/{SAMPLE_FILE}:{TESTS_ONLY_LINE}:");
    assert!(report.iter().any(|said| said.starts_with(&tests_only)));
}
