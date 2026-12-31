// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The names development/test_plan.yml is written with (its keys and its stages), and those of the programs that its
//! run starts and of what they print.

use crate::constants::worktrees::WORKTREE;

pub(crate) const CHECKED_FILES: &str = "checked_files";
pub(crate) const FEATURES: &str = "features";
pub(crate) const PROFILE: &str = "profile";
pub(crate) const STAGES: &str = "stages";
pub(crate) const STEPS: &str = "steps";
pub(crate) const RUN_BY_HAND: &str = "tests_run_by_hand";
pub(crate) const TEST_PROGRAMS_READ: &str = "test_programs_read";
pub(crate) const TOOL_VERSIONS: &str = "tool_versions";
pub(crate) const TEST_TIME_LIMITS: &str = "test_time_limits";
pub(crate) const PLAN: [&str; 9] = [
    CHECKED_FILES,
    FEATURES,
    PROFILE,
    STAGES,
    STEPS,
    RUN_BY_HAND,
    TEST_PROGRAMS_READ,
    TOOL_VERSIONS,
    TEST_TIME_LIMITS,
];

/// The keys of the time limits: a tour's, any other test's, and the tests with limits of their own.
pub(crate) const TOUR_CLOCK_SECONDS: &str = "tour_clock_seconds";
pub(crate) const TEST_PROCESSOR_SECONDS: &str = "test_processor_seconds";
pub(crate) const OVER_LIMIT: &str = "over_limit";
pub(crate) const TIME_LIMITS: [&str; 3] = [TOUR_CLOCK_SECONDS, TEST_PROCESSOR_SECONDS, OVER_LIMIT];

/// The word that names every test program among those that read more than their crates.
pub(crate) const EVERY: &str = "every";

pub(crate) const COMMAND: &str = "command";
pub(crate) const EACH: &str = "each";
pub(crate) const AFTER: &str = "after";
pub(crate) const IN_TURN: &str = "in_turn";
pub(crate) const READS: &str = "reads";
pub(crate) const READS_CRATES: &str = "reads_crates";
pub(crate) const CLOCK_SECONDS_LIMIT: &str = "clock_seconds_limit";
pub(crate) const COMPILES_NOTHING: &str = "compiles_nothing";
pub(crate) const RUNS_IN_MAIN_CHECKOUT: &str = "runs_in_main_checkout";
pub(crate) const SHOWS_OUTPUT: &str = "shows_output";
pub(crate) const STEP: [&str; 11] = [
    COMMAND,
    EACH,
    STAGES,
    AFTER,
    IN_TURN,
    READS,
    READS_CRATES,
    CLOCK_SECONDS_LIMIT,
    COMPILES_NOTHING,
    RUNS_IN_MAIN_CHECKOUT,
    SHOWS_OUTPUT,
];

/// What a command names besides, which the helper works out for each run.
pub(crate) const HELPER: &str = "helper";
pub(crate) const TESTS: &str = "tests";
pub(crate) const TIME_EACH_TEST: &str = "time_each_test";
pub(crate) const NEXTEST_CONFIG: &str = "nextest_config";

pub(crate) const CHECK_CHANGES: &str = "check_changes";
/// The whole check runs its own steps after those of check_changes.
pub(crate) const CHECK: &str = "check";
/// What a landing does besides the check.
pub(crate) const LAND: &str = "land";
pub(crate) const PUSH: &str = "push";
/// The steps that run by their names.
pub(crate) const BY_HAND: &str = "by_hand";

/// The variable that says how many tests cargo-nextest runs side by side.
pub(crate) const TEST_THREADS: &str = "NEXTEST_TEST_THREADS";

/// The locks in the scratch folder of a copy of the repository: that of its check, and in the main checkout that of a
/// landing.
pub(crate) const CHECK_LOCK: &str = "check.lock";
pub(crate) const LANDING_LOCK: &str = "landing.lock";

/// The ending of the file that the system's time program writes while a step runs, beside the step's output.
pub(crate) const TIMES_FILE: &str = "times";
/// The files of a run's folder that its tests read and write: the digest of each test program, a line for each test that
/// ran, and a line for each test there is.
pub(crate) const TEST_DIGESTS: &str = "test_digests";
pub(crate) const TEST_RESULTS: &str = "test_results";
pub(crate) const TEST_LIST: &str = "test_list";
/// What a step's line in the record of the times says in the place of a test program, and what the table of the
/// tests' times calls each of its rows.
pub(crate) const TIMED_STEP: &str = "step";
pub(crate) const TIMED_TEST: &str = "test";

pub(crate) const MAKE: &str = "make";
pub(crate) const RUST_COMPILER: &str = "rustc";
pub(crate) const DATE: &str = "date";
pub(crate) const LIST_PROCESSES: &str = "ps";
/// How cargo is asked for the workspace's own crates.
pub(crate) const LIST_CRATES: [&str; 5] = [
    "metadata",
    "--format-version=1",
    "--no-deps",
    "--manifest-path",
    "src/Cargo.toml",
];

/// The words of git's commands.
pub(crate) const DIFF: &str = "diff";
pub(crate) const SHOW: &str = "show";
pub(crate) const REBASE: &str = "rebase";
pub(crate) const LIST_WORKTREES: [&str; 3] = [WORKTREE, "list", "--porcelain"];
/// The commits that a branch has and main has not, oldest first: each one's short id, time and first line, cut where it
/// is long, and on the next line how many lines it adds and removes.
pub(crate) const COMMITS_ABOVE_MAIN: [&str; 6] = [
    "log",
    "--reverse",
    "--date=format:%Y-%m-%d %H:%M",
    "--format=%h %cd %<(100,trunc)%s",
    "--shortstat",
    "main..HEAD",
];

/// The names in cargo-nextest's list of a test program's tests.
pub(crate) const LISTED_TESTS: &str = "testcases";
pub(crate) const LISTED_AS_IGNORED: &str = "ignored";
