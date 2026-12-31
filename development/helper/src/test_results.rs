// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! How each test of a run ended, a line a test in the run's folder: the digest of what its program reads, how it ended,
//! and its program with its name.

use std::fs;
use std::path::Path;

use crate::constants::check_runs::{FAILED, PASSED};
use crate::constants::test_plan::TEST_RESULTS;
use crate::test_times::append_text;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum TestOutcome {
    Passed,
    Failed,
}

impl TestOutcome {
    pub(crate) fn of_success(is_success: bool) -> TestOutcome {
        if is_success {
            TestOutcome::Passed
        } else {
            TestOutcome::Failed
        }
    }

    /// The outcome as a file says it.
    pub(crate) fn word(self) -> &'static str {
        match self {
            TestOutcome::Passed => PASSED,
            TestOutcome::Failed => FAILED,
        }
    }

    fn from_word(word: &str) -> Option<TestOutcome> {
        let outcomes = [TestOutcome::Passed, TestOutcome::Failed];
        outcomes.into_iter().find(|outcome| outcome.word() == word)
    }
}

/// `test` is the program's name and the test's own.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct TestResult {
    pub(crate) digest: String,
    pub(crate) outcome: TestOutcome,
    pub(crate) test: String,
}

impl TestResult {
    /// The results of a run, read from its folder.
    pub(crate) fn all_of(run_folder: &Path) -> Vec<TestResult> {
        let written = fs::read_to_string(run_folder.join(TEST_RESULTS)).unwrap_or_default();
        written.lines().filter_map(TestResult::from_line).collect()
    }

    pub(crate) fn from_line(line: &str) -> Option<TestResult> {
        let (digest, rest) = line.split_once(' ')?;
        let (outcome, test) = rest.split_once(' ')?;
        Some(TestResult {
            digest: digest.to_string(),
            outcome: TestOutcome::from_word(outcome)?,
            test: test.to_string(),
        })
    }

    pub(crate) fn line(&self) -> String {
        format!("{} {} {}\n", self.digest, self.outcome.word(), self.test)
    }

    pub(crate) fn add_to(&self, run_folder: &Path) -> Result<(), String> {
        append_text(&run_folder.join(TEST_RESULTS), &self.line())
    }
}
