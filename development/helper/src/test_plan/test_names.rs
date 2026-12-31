// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The check of the test plan and of the words a person asks for against the tests there are, as cargo-nextest lists
//! them: the tests marked #[ignore] are those listed as run by hand, and each word is part of a test's name.

use std::collections::BTreeSet;

use llamatron_core::data::Data;

use super::plan::Plan;
use crate::constants::test_plan::{LISTED_AS_IGNORED, LISTED_TESTS};
use crate::text::{MSG_TEST_IGNORED, MSG_TEST_NOT_IGNORED};

/// A test as cargo-nextest lists it: its package with its name, as the plan names one, and whether it is marked
/// #[ignore].
struct ListedTest {
    named: (String, String),
    is_ignored: bool,
}

/// Which tests the plan lists as run by hand and are not, or are and it does not list, by the list of tests
/// cargo-nextest gives as JSON.
pub(super) fn problems(plan: &Plan, list: &Data) -> Vec<String> {
    let mut tests = listed_tests(list);
    tests.retain(|test| test.is_ignored);
    let ignored: BTreeSet<_> = tests.iter().map(|test| &test.named).collect();
    let by_hand: BTreeSet<_> = plan.run_by_hand.iter().collect();
    let not_ignored = by_hand.difference(&ignored);
    let not_ignored = not_ignored.map(|(_, name)| format!("{MSG_TEST_NOT_IGNORED}{name}"));
    let not_listed = ignored.difference(&by_hand);
    let not_listed = not_listed.map(|(_, name)| format!("{MSG_TEST_IGNORED}{name}"));
    not_ignored.chain(not_listed).collect()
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
    use llamatron_model::file::data::loading::load;

    use super::super::testing::plan;
    use super::*;

    /// What is wrong with the tests' own plan, where a crate has some tests, each with whether it is ignored.
    fn problems_with(tests: &[(&str, bool)]) -> Vec<String> {
        let tests: Vec<String> = tests
            .iter()
            .map(|(name, is_ignored)| format!(r#""{name}": {{"ignored": {is_ignored}}}"#))
            .collect();
        let program = format!(
            r#"{{"package-name": "llamatron-tests-sets", "testcases": {{{}}}}}"#,
            tests.join(", ")
        );
        let list = format!(r#"{{"rust-suites": {{"program": {program}}}}}"#);
        problems(&plan(), &load(&list).expect("the list is read"))
    }

    #[test]
    fn a_test_listed_as_run_by_hand_that_is_not_ignored_and_an_ignored_one_not_listed_are_named() {
        let found = problems_with(&[("tour::arrange", false), ("window::real", true)]);
        assert_eq!(found, Vec::<String>::new());
        let expected = [
            format!("{MSG_TEST_NOT_IGNORED}window::real"),
            format!("{MSG_TEST_IGNORED}tour::arrange"),
        ];
        let found = problems_with(&[("tour::arrange", true), ("window::real", false)]);
        assert_eq!(found, expected);
    }
}
