// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The record of the runs of check-changes and of the whole check in a lane since its last landing: when each started
//! and how it ended, how each test in it ended, and the files that check-changes passed on last. One file a lane, a
//! line for each thing, which its first word names.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::{fmt, fs};

use llamatron_strings::named;
use llamatron_strings::text::fill;

use crate::constants::check_runs::{CHANGES_PASSED, ENDED, STARTED, TEST};
use crate::constants::records::DIGEST_LENGTH;
use crate::constants::test_plan::{CHECK, CHECK_CHANGES};
use crate::test_results::{TestOutcome, TestResult};
use crate::test_times::{append_text, problem_at, time_now};
use crate::text::{
    MSG_CHECK_RUN_COUNTS, MSG_NONE_REPEATED, MSG_ONCE, MSG_REPEATED_TESTS, MSG_RUNS_UNFINISHED,
    MSG_TEST_RUN_COUNTS, MSG_TIMES_OFTEN, MSG_UNRELIABLE_TESTS,
};
use crate::work_lanes::WorkLanes;

/// The folder of the record in the main checkout.
const CHECK_RUNS: &str = "scratch/check_runs";

pub(crate) struct CheckRuns {
    file: PathBuf,
}

impl CheckRuns {
    pub(crate) fn of_lane(main: &Path, lane: &str) -> CheckRuns {
        CheckRuns {
            file: main.join(CHECK_RUNS).join(lane),
        }
    }

    /// Those of the lane whose build this program is.
    pub(crate) fn of_this_build() -> CheckRuns {
        let lanes = WorkLanes::of_this_build();
        CheckRuns::of_lane(lanes.main(), &WorkLanes::lane_of_this_build())
    }

    fn add(&self, lines: &str) -> Result<(), String> {
        let folder = self.file.with_file_name("");
        fs::create_dir_all(&folder).map_err(problem_at(folder.display()))?;
        append_text(&self.file, lines)
    }

    pub(crate) fn add_start(&self, stage: &str) -> Result<(), String> {
        self.add(&format!("{STARTED} {stage} {}\n", time_now()?))
    }

    pub(crate) fn add_end(&self, outcome: TestOutcome) -> Result<(), String> {
        self.add(&format!("{ENDED} {} {}\n", outcome.word(), time_now()?))
    }

    /// A digest is cut to the length that the names of the records have.
    pub(crate) fn add_results(&self, results: &[TestResult]) -> Result<(), String> {
        let line = |result: &TestResult| {
            let digest = result.digest.chars().take(DIGEST_LENGTH).collect();
            let result = TestResult {
                digest,
                ..result.clone()
            };
            format!("{TEST} {}", result.line())
        };
        self.add(&results.iter().map(line).collect::<String>())
    }

    pub(crate) fn add_changes_passed(&self, stamp: &str) -> Result<(), String> {
        self.add(&format!("{CHANGES_PASSED} {stamp}\n"))
    }

    /// The stamp of the files that check-changes passed on last.
    pub(crate) fn last_changes_passed(&self) -> Option<String> {
        let written = self.text();
        let mut stamps = written.lines().rev().filter_map(line_after(CHANGES_PASSED));
        stamps.next().map(str::to_string)
    }

    fn text(&self) -> String {
        fs::read_to_string(&self.file).unwrap_or_default()
    }

    pub(crate) fn counts(&self) -> RunCounts {
        RunCounts::from_text(&self.text())
    }

    /// The next runs are counted from here.
    pub(crate) fn delete(&self) -> Result<(), String> {
        if self.file.exists() {
            fs::remove_file(&self.file).map_err(problem_at(self.file.display()))?;
        }
        Ok(())
    }
}

/// The rest of a line whose first word is one.
fn line_after(word: &str) -> impl Fn(&str) -> Option<&str> + '_ {
    move |line| line.strip_prefix(word)?.strip_prefix(' ')
}

/// `repeated` is how many times a test ran on files that it had run on before, and `unreliable` the tests that failed
/// and then passed on the same files.
#[derive(Default)]
pub(crate) struct RunCounts {
    changes: usize,
    whole: usize,
    failed: usize,
    unfinished: usize,
    tests_run: usize,
    tests: usize,
    repeated: usize,
    unreliable: BTreeSet<String>,
}

impl RunCounts {
    fn from_text(text: &str) -> RunCounts {
        let words = |word| text.lines().filter_map(line_after(word));
        let count_of = |word, first: &str| {
            let is_first = |line: &&str| line.split(' ').next() == Some(first);
            words(word).filter(is_first).count()
        };
        let ends = words(ENDED).count();
        let mut counts = RunCounts {
            changes: count_of(STARTED, CHECK_CHANGES),
            whole: count_of(STARTED, CHECK),
            failed: count_of(ENDED, TestOutcome::Failed.word()),
            unfinished: words(STARTED).count().saturating_sub(ends),
            ..RunCounts::default()
        };
        let mut last: BTreeMap<(String, String), TestOutcome> = BTreeMap::new();
        let mut names = BTreeSet::new();
        for result in words(TEST).filter_map(TestResult::from_line) {
            counts.tests_run += 1;
            names.insert(result.test.clone());
            let before = last.insert((result.digest, result.test.clone()), result.outcome);
            counts.repeated += usize::from(before.is_some());
            if (before, result.outcome) == (Some(TestOutcome::Failed), TestOutcome::Passed) {
                counts.unreliable.insert(result.test);
            }
        }
        counts.tests = names.len();
        counts
    }
}

impl fmt::Display for RunCounts {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        let runs = [
            (fill::COUNT, times(self.changes).into()),
            (fill::TOTAL, times(self.whole).into()),
            (fill::NUMBER, self.failed.into()),
        ];
        write!(out, "{}", named(MSG_CHECK_RUN_COUNTS, &runs))?;
        if self.unfinished > 0 {
            let count = [(fill::COUNT, self.unfinished.into())];
            write!(out, "{}", named(MSG_RUNS_UNFINISHED, &count))?;
        }
        let tests = [
            (fill::COUNT, times(self.tests_run).into()),
            (fill::TOTAL, self.tests.into()),
        ];
        write!(out, "\n{}", named(MSG_TEST_RUN_COUNTS, &tests))?;
        match self.repeated {
            0 => write!(out, "{MSG_NONE_REPEATED}")?,
            count => {
                let count = [(fill::COUNT, times(count).into())];
                write!(out, "{}", named(MSG_REPEATED_TESTS, &count))?;
            }
        }
        for test in &self.unreliable {
            write!(out, "\n{MSG_UNRELIABLE_TESTS}{test}")?;
        }
        Ok(())
    }
}

/// How often something happened: once, or its count.
fn times(count: usize) -> String {
    if count == 1 {
        return MSG_ONCE.to_string();
    }
    named(MSG_TIMES_OFTEN, &[(fill::COUNT, count.into())])
}
