// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The tests there are, as cargo-nextest lists them: whether those marked #[ignore] are the ones that the test plan
//! lists as run by hand, and how many of the others run now.

use std::collections::{BTreeMap, BTreeSet};

use llamatron_core::data::Data;
use llamatron_strings::named;
use llamatron_strings::text::fill;

use super::plan::Plan;
use crate::constants::records::TOURS_PROGRAM;
use crate::constants::test_plan::{LISTED_AS_IGNORED, LISTED_TESTS};
use crate::recorded_passes::{package_of, CheckedTest};
use crate::text::{MSG_TESTS_NOT_RUN, MSG_TESTS_RUN, MSG_TEST_IGNORED, MSG_TEST_NOT_IGNORED};

/// How the name of each of the program's packages starts.
const PACKAGE_START: &str = "llamatron-";

struct ListedTest {
    package: String,
    test: CheckedTest,
    is_ignored: bool,
}

impl ListedTest {
    /// The tests of one program, by its name.
    fn all_of(program: &Data, listed: &Data) -> Vec<ListedTest> {
        let package = listed.get("package-name").and_then(Data::as_str);
        let (Some(program), Some(package)) = (program.as_str(), package) else {
            return Vec::new();
        };
        let mut tests = Vec::new();
        for (name, test) in listed
            .get(LISTED_TESTS)
            .map(Data::pairs)
            .unwrap_or_default()
        {
            tests.push(ListedTest {
                package: package.to_string(),
                test: CheckedTest {
                    program: program.to_string(),
                    name: name.as_written(),
                },
                is_ignored: test.get(LISTED_AS_IGNORED).is_some_and(Data::is_true),
            });
        }
        tests
    }
}

/// The tests that cargo-nextest lists as JSON.
pub(super) struct TestList(Vec<ListedTest>);

impl TestList {
    pub(super) fn from_data(list: &Data) -> TestList {
        let programs = list.get("rust-suites").map(Data::pairs).unwrap_or_default();
        let tests = programs
            .iter()
            .flat_map(|(program, listed)| ListedTest::all_of(program, listed));
        TestList(tests.collect())
    }

    /// Which tests the plan lists as run by hand and are not, or are and it does not list.
    pub(super) fn problems(&self, plan: &Plan) -> Vec<String> {
        let ignored = self.0.iter().filter(|test| test.is_ignored);
        let ignored: BTreeSet<(String, String)> = ignored
            .map(|test| (test.package.clone(), test.test.name.clone()))
            .collect();
        let by_hand: BTreeSet<(String, String)> = plan.run_by_hand.iter().cloned().collect();
        let not_ignored = by_hand.difference(&ignored);
        let not_ignored = not_ignored.map(|(_, name)| format!("{MSG_TEST_NOT_IGNORED}{name}"));
        let not_listed = ignored.difference(&by_hand);
        let not_listed = not_listed.map(|(_, name)| format!("{MSG_TEST_IGNORED}{name}"));
        not_ignored.chain(not_listed).collect()
    }

    /// The tests that the check runs.
    pub(super) fn into_checked(self) -> Vec<CheckedTest> {
        let checked = self.0.into_iter().filter(|test| !test.is_ignored);
        checked.map(|test| test.test).collect()
    }
}

/// How many tests and tours there are.
pub(super) struct TestCounts {
    tests: usize,
    tours: usize,
}

impl TestCounts {
    pub(super) fn of(tests: &[CheckedTest]) -> TestCounts {
        let is_tour = |test: &&CheckedTest| test.program == TOURS_PROGRAM;
        let tours = tests.iter().filter(is_tour).count();
        TestCounts {
            tests: tests.len() - tours,
            tours,
        }
    }

    /// How many of all the tests run, in which crates, and how many do not.
    pub(super) fn said(&self, to_run: &[CheckedTest]) -> String {
        let run = TestCounts::of(to_run);
        let words = [
            (fill::COUNT, run.tests.into()),
            (fill::TOTAL, self.tests.into()),
            (fill::NUMBER, run.tours.into()),
            (fill::MOST, self.tours.into()),
        ];
        let mut said = named(MSG_TESTS_RUN, &words);
        if !to_run.is_empty() {
            said.push_str(&format!(": {}", crates_of(to_run)));
        }
        let left = [
            (fill::COUNT, (self.tests - run.tests).into()),
            (fill::NUMBER, (self.tours - run.tours).into()),
        ];
        format!("{said}\n{}", named(MSG_TESTS_NOT_RUN, &left))
    }
}

/// The crates of some tests, each with how many of them it has.
fn crates_of(tests: &[CheckedTest]) -> String {
    let mut counts: BTreeMap<&str, usize> = BTreeMap::new();
    for test in tests {
        let package = package_of(&test.program);
        let short = package.strip_prefix(PACKAGE_START).unwrap_or(package);
        *counts.entry(short).or_default() += 1;
    }
    let said = counts.iter().map(|(name, count)| format!("{name} {count}"));
    said.collect::<Vec<_>>().join(", ")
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
        TestList::from_data(&load(&list).expect("the list is read")).problems(&plan())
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
