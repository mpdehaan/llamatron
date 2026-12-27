// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The check of the names in the test plan against the tests there are, as cargo-nextest lists them, and the files there
//! are: each name is a test's, each word is part of one, the tests marked #[ignore] are those listed as run by hand, and
//! each line of tests_for_code names a file or folder.

use std::collections::BTreeSet;
use std::path::Path;

use llamatron_core::data::Data;

use super::plan::Plan;
use crate::constants::test_plan::{LISTED_AS_IGNORED, LISTED_TESTS};
use crate::text::{
    MSG_CODE_MISSING, MSG_TEST_IGNORED, MSG_TEST_NOT_IGNORED, MSG_TEST_UNKNOWN, MSG_WORD_UNKNOWN,
};

/// A test as cargo-nextest lists it: its package with its name, as the plan names one, and whether it is marked
/// #[ignore].
struct ListedTest {
    named: (String, String),
    is_ignored: bool,
}

/// What is wrong with the names of the plan, by the list of tests cargo-nextest gives as JSON and the files under the
/// top folder.
pub(super) fn problems(plan: &Plan, top: &Path, list: &Data) -> Vec<String> {
    let tests = listed_tests(list);
    let every: BTreeSet<_> = tests.iter().map(|test| &test.named).collect();
    let mut ignored = every.clone();
    ignored.retain(|named| {
        tests
            .iter()
            .any(|test| test.is_ignored && test.named == **named)
    });
    let by_hand: BTreeSet<_> = plan.run_by_hand.iter().collect();
    let mut problems = BTreeSet::new();
    for name in unknown_names(plan, &every) {
        problems.insert(format!("{MSG_TEST_UNKNOWN}{name}"));
    }
    for (_, name) in by_hand.difference(&ignored) {
        problems.insert(format!("{MSG_TEST_NOT_IGNORED}{name}"));
    }
    for (_, name) in ignored.difference(&by_hand) {
        problems.insert(format!("{MSG_TEST_IGNORED}{name}"));
    }
    for line in &plan.tests_for_code {
        if !top.join(&line.path).exists() {
            problems.insert(format!("{MSG_CODE_MISSING}{}", line.path));
        }
        for word in unknown_words(&line.words, list) {
            problems.insert(format!("{}: {MSG_WORD_UNKNOWN}{word}", line.path));
        }
    }
    problems.into_iter().collect()
}

/// The words, of some, that no test's name contains.
pub(super) fn unknown_words<'word>(words: &'word [String], list: &Data) -> Vec<&'word str> {
    let tests = listed_tests(list);
    let is_in_none = |word: &&String| !tests.iter().any(|test| test.named.1.contains(*word));
    words
        .iter()
        .filter(is_in_none)
        .map(String::as_str)
        .collect()
}

/// The names in the plan that no test has, and the starts of names that no test's name has.
fn unknown_names<'plan>(plan: &'plan Plan, every: &BTreeSet<&(String, String)>) -> Vec<&'plan str> {
    let has_name = |is_it: &dyn Fn(&str) -> bool| every.iter().any(|(_, name)| is_it(name));
    let mut unknown: Vec<&String> = Vec::new();
    let is_no_start = |start: &&String| !has_name(&|name| name.starts_with(*start));
    for group in &plan.test_groups {
        unknown.extend(group.tests.iter().filter(is_no_start));
    }
    let is_no_test = |needed: &&String| !has_name(&|name| name == *needed);
    for step in &plan.steps {
        unknown.extend(step.tests_that_must_pass.iter().filter(is_no_test));
    }
    for named in &plan.sharing_threads {
        if !every.contains(named) {
            unknown.push(&named.1);
        }
    }
    unknown.into_iter().map(String::as_str).collect()
}

fn listed_tests(list: &Data) -> Vec<ListedTest> {
    let programs = list.get("rust-suites").map(Data::pairs).unwrap_or_default();
    let tests = programs.iter().flat_map(|(_, program)| {
        let package = program.get("package-name").and_then(Data::as_str);
        let tests = program.get(LISTED_TESTS).map(Data::pairs);
        tests
            .unwrap_or_default()
            .iter()
            .filter_map(move |(name, test)| {
                Some(ListedTest {
                    named: (package?.to_string(), name.as_str()?.to_string()),
                    is_ignored: test.get(LISTED_AS_IGNORED).is_some_and(Data::is_true),
                })
            })
    });
    tests.collect()
}

#[cfg(test)]
mod tests {
    use std::fs;

    use llamatron_model::file::data::loading::load;

    use super::super::testing::{plan, test_folder};
    use super::*;

    /// What is wrong with the tests' own plan, where a crate has some tests, each with whether it is ignored, and the
    /// top folder has some folders.
    fn problems_with(top: &str, folders: &[&str], tests: &[(&str, bool)]) -> Vec<String> {
        let top = test_folder(top);
        for folder in folders {
            fs::create_dir_all(top.join(folder)).expect("the folder is made");
        }
        let tests: Vec<String> = tests
            .iter()
            .map(|(name, is_ignored)| format!(r#""{name}": {{"ignored": {is_ignored}}}"#))
            .collect();
        let program = format!(
            r#"{{"package-name": "llamatron-tests", "testcases": {{{}}}}}"#,
            tests.join(", ")
        );
        let list = format!(r#"{{"rust-suites": {{"program": {program}}}}}"#);
        problems(&plan(), &top, &load(&list).expect("the list is read"))
    }

    #[test]
    fn a_name_of_no_test_or_file_a_word_of_no_test_and_an_ignored_test_not_listed_are_named() {
        let every = [
            ("walk::pages", false),
            ("notes::every", false),
            ("tour::arrange", false),
            ("window::real", true),
        ];
        let found = problems_with("test-names-right", &["src/high/text.md"], &every);
        assert_eq!(found, Vec::<String>::new());
        let others = [
            ("walks", false),
            ("note::every_one", false),
            ("tour::arrange", true),
            ("window::real", false),
        ];
        let expected = [
            format!("{MSG_TEST_UNKNOWN}walk::"),
            format!("{MSG_TEST_UNKNOWN}notes::every"),
            format!("{MSG_TEST_NOT_IGNORED}window::real"),
            format!("{MSG_TEST_IGNORED}tour::arrange"),
            format!("src: {MSG_WORD_UNKNOWN}notes"),
            format!("{MSG_CODE_MISSING}src/high/text.md"),
        ];
        let found = problems_with("test-names-wrong", &["src/high"], &others);
        let found: BTreeSet<String> = found.into_iter().collect();
        assert_eq!(found, BTreeSet::from(expected));
    }
}
