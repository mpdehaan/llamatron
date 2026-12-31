// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! How long a test may take: a tour by the clock, since it waits for the browser, and any other test in seconds of the
//! processors, which other programs change least. The tests that took longer when the limits were set have limits of
//! their own. No limit goes up, and no test gets one of its own later.

use std::path::Path;

use llamatron_core::data::Data;
use llamatron_model::file::data::loading::load;
use llamatron_strings::named;
use llamatron_strings::text::fill;

use super::plan::PlanEntry;
use super::PLAN_FILE;
use crate::constants::records::TOURS_PROGRAM;
use crate::constants::test_plan::{
    OVER_LIMIT, SHOW, TEST_PROCESSOR_SECONDS, TEST_TIME_LIMITS, TIME_LIMITS, TOUR_CLOCK_SECONDS,
};
use crate::constants::worktrees::MAIN_BRANCH;
use crate::program_output::git;
use crate::recorded_passes::{package_of, CheckedTest};
use crate::text::{
    ERR_PLAN_VALUE, MSG_LIMIT_ADDED, MSG_LIMIT_OF_NO_TEST, MSG_LIMIT_RAISED, MSG_TEST_TOOK_CLOCK,
    MSG_TEST_TOOK_PROCESSOR,
};

/// The limits of the plan, in whole seconds.
pub(super) struct TimeLimits {
    tour_clock: u32,
    test_processor: u32,
    over_limit: Vec<LongTest>,
}

/// A test with a limit of its own.
struct LongTest {
    package: String,
    name: String,
    seconds: u32,
}

impl LongTest {
    fn is(&self, test: &CheckedTest) -> bool {
        self.package == package_of(&test.program) && self.name == test.name
    }
}

impl TimeLimits {
    /// The limits in the plan's mapping of them.
    pub(super) fn from_data(data: &Data) -> Result<TimeLimits, String> {
        let limits = PlanEntry::new(TEST_TIME_LIMITS, data, &TIME_LIMITS)?;
        let packages = limits.read_each(OVER_LIMIT, |package, tests| {
            let of_one = |(name, seconds): &(Data, Data)| {
                let seconds = seconds.as_i64().and_then(|seconds| seconds.try_into().ok());
                let wrong = || format!("{package}: {}: {ERR_PLAN_VALUE}", name.as_written());
                Ok(LongTest {
                    package: package.to_string(),
                    name: name.as_written(),
                    seconds: seconds.ok_or_else(wrong)?,
                })
            };
            tests.pairs().iter().map(of_one).collect()
        });
        let packages: Vec<Vec<LongTest>> = packages?;
        Ok(TimeLimits {
            tour_clock: limits.needed_seconds(TOUR_CLOCK_SECONDS)?,
            test_processor: limits.needed_seconds(TEST_PROCESSOR_SECONDS)?,
            over_limit: packages.into_iter().flatten().collect(),
        })
    }

    /// The limits that the plan had at a commit; none where it had none yet.
    fn from_commit(top: &Path, commit: &str) -> Result<Option<TimeLimits>, String> {
        let text = git(top, &[SHOW, &format!("{commit}:{PLAN_FILE}")])?;
        let plan = load(&text).map_err(|problem| problem.0)?;
        plan.get(TEST_TIME_LIMITS)
            .map(TimeLimits::from_data)
            .transpose()
    }

    /// What to say of a test that took longer than it may, by its seconds by the clock and of the processors.
    pub(super) fn passed_by(
        &self,
        test: &CheckedTest,
        (clock, processor): (f64, f64),
    ) -> Option<String> {
        let (took, limit, text) = if test.program == TOURS_PROGRAM {
            (clock, self.tour_clock, MSG_TEST_TOOK_CLOCK)
        } else {
            (processor, self.test_processor, MSG_TEST_TOOK_PROCESSOR)
        };
        let own = self.over_limit.iter().find(|long| long.is(test));
        let limit = own.map_or(limit, |long| long.seconds);
        let words = [
            (fill::COUNT, format!("{took:.1}").into()),
            (fill::MOST, limit.to_string().into()),
            (fill::NAME, test.name.as_str().into()),
        ];
        (took > f64::from(limit)).then(|| named(text, &words))
    }

    /// What is wrong with the limits: one that is of no test, or that went up or was added since the last commit or
    /// since the branch left main.
    pub(super) fn problems(
        &self,
        top: &Path,
        tests: &[CheckedTest],
    ) -> Result<Vec<String>, String> {
        let mut problems: Vec<String> = self
            .over_limit
            .iter()
            .filter(|long| !tests.iter().any(|test| long.is(test)))
            .map(|long| format!("{MSG_LIMIT_OF_NO_TEST}{}", long.name))
            .collect();
        let left_main = git(top, &["merge-base", "HEAD", MAIN_BRANCH])?;
        for commit in ["HEAD", &left_main] {
            if let Some(before) = TimeLimits::from_commit(top, commit)? {
                problems.extend(self.raised_since(&before));
            }
        }
        problems.sort();
        problems.dedup();
        Ok(problems)
    }

    fn raised_since(&self, before: &TimeLimits) -> Vec<String> {
        let shared = [
            (TOUR_CLOCK_SECONDS, before.tour_clock, self.tour_clock),
            (
                TEST_PROCESSOR_SECONDS,
                before.test_processor,
                self.test_processor,
            ),
        ];
        let mut problems = Vec::new();
        for (name, was, now) in shared {
            problems.extend((now > was).then(|| format!("{MSG_LIMIT_RAISED}{name}")));
        }
        for long in &self.over_limit {
            let same = |other: &&LongTest| other.package == long.package && other.name == long.name;
            match before.over_limit.iter().find(same) {
                None => problems.push(format!("{MSG_LIMIT_ADDED}{}", long.name)),
                Some(was) if long.seconds > was.seconds => {
                    problems.push(format!("{MSG_LIMIT_RAISED}{}", long.name));
                }
                Some(_) => {}
            }
        }
        problems
    }
}
