// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The folders of what the check records of its runs, and the words that the record of its runs is written with.

/// In the main checkout, which every lane's checks share: the passes, the times of the tests, and the runs of each lane.
pub(crate) const PASSES: &str = "scratch/check_passes";
pub(crate) const TEST_TIMES: &str = "scratch/test_times";
pub(crate) const CHECK_RUNS: &str = "scratch/check_runs";
/// How the path of each run's own folder starts in the worktree where it runs.
pub(crate) const RUN_FOLDERS: &str = "scratch/run/check_steps.";

/// The first word of a line: a run of the check that started, one that ended, a test that ran, and before the stamp of
/// the files that check-changes passed on.
pub(crate) const STARTED: &str = "started";
pub(crate) const ENDED: &str = "ended";
pub(crate) const TEST: &str = "test";
pub(crate) const CHANGES_PASSED: &str = "changes_passed";

/// How a run or a test ended.
pub(crate) const PASSED: &str = "passed";
pub(crate) const FAILED: &str = "failed";
