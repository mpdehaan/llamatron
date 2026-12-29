// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The names development/test_plan.yml is written with (its keys, and the values that are one of a few), and those of
//! the programs that its run starts and of what they print.

use crate::constants::worktrees::WORKTREE;

pub(crate) const CHECKED_FILES: &str = "checked_files";
pub(crate) const FEATURES: &str = "features";
pub(crate) const STAGES: &str = "stages";
pub(crate) const STEPS: &str = "steps";
pub(crate) const TEST_GROUPS: &str = "test_groups";
pub(crate) const SHARING_THREADS: &str = "tests_sharing_threads";
pub(crate) const RUN_BY_HAND: &str = "tests_run_by_hand";
pub(crate) const TESTS_FOR_CODE: &str = "tests_for_code";
pub(crate) const TEST_PROGRAMS_READ: &str = "test_programs_read";
pub(crate) const TOOL_VERSIONS: &str = "tool_versions";
pub(crate) const PLAN: [&str; 10] = [
    CHECKED_FILES,
    FEATURES,
    STAGES,
    STEPS,
    TEST_GROUPS,
    SHARING_THREADS,
    RUN_BY_HAND,
    TESTS_FOR_CODE,
    TEST_PROGRAMS_READ,
    TOOL_VERSIONS,
];

pub(crate) const PLACES: &str = "places";
pub(crate) const TESTS: &str = "tests";
pub(crate) const SHARING: [&str; 2] = [PLACES, TESTS];

pub(crate) const PROFILE: &str = "profile";
pub(crate) const CHANGED_FILES: &str = "changed_files";
pub(crate) const SINCE_MAIN: &str = "since_main";
pub(crate) const EVERY: &str = "every";
pub(crate) const ON_MAIN: &str = "on_main";
pub(crate) const LETS_COMMIT: &str = "lets_commit";
pub(crate) const STAGE: [&str; 4] = [PROFILE, CHANGED_FILES, ON_MAIN, LETS_COMMIT];

pub(crate) const COMMAND: &str = "command";
pub(crate) const EACH: &str = "each";
pub(crate) const AFTER: &str = "after";
pub(crate) const IN_TURN: &str = "in_turn";
pub(crate) const READS: &str = "reads";
pub(crate) const READS_CRATES: &str = "reads_crates";
pub(crate) const CLOCK_SECONDS_LIMIT: &str = "clock_seconds_limit";
pub(crate) const TESTS_THAT_MUST_PASS: &str = "tests_that_must_pass";
pub(crate) const COMPILES_NOTHING: &str = "compiles_nothing";
pub(crate) const SHOWS_LINES_WITH: &str = "shows_lines_with";
pub(crate) const RUNS_IN_MAIN_CHECKOUT: &str = "runs_in_main_checkout";
pub(crate) const STEP: [&str; 12] = [
    COMMAND,
    EACH,
    STAGES,
    AFTER,
    IN_TURN,
    READS,
    READS_CRATES,
    CLOCK_SECONDS_LIMIT,
    TESTS_THAT_MUST_PASS,
    COMPILES_NOTHING,
    SHOWS_LINES_WITH,
    RUNS_IN_MAIN_CHECKOUT,
];

/// What a command names besides, which the helper works out for each run.
pub(crate) const HELPER: &str = "helper";
pub(crate) const TIME_EACH_TEST: &str = "time_each_test";
pub(crate) const NEXTEST_CONFIG: &str = "nextest_config";

/// The variable in which a person asks for tests by words of their names, and the word that asks for every test.
pub(crate) const ASKED_TESTS: &str = "TESTS";
pub(crate) const EVERY_ASKED: &str = "all";

/// The variable that says how many tests cargo-nextest runs side by side.
pub(crate) const TEST_THREADS: &str = "NEXTEST_TEST_THREADS";

/// The stage that a landing runs, and the stage whose steps run by their names.
pub(crate) const LAND: &str = "land";
pub(crate) const BY_HAND: &str = "by_hand";

/// The landing's lock, a folder in the main checkout's scratch folder, and the file in it that names the landing that
/// has it, by its branch and its process.
pub(crate) const LOCK: &str = "landing_lock";
pub(crate) const OWNER: &str = "owner";

/// The endings of the files that save a step's exit code and its seconds, beside its output, and of the one that the
/// system's time program writes while the step runs.
pub(crate) const CODE_FILE: &str = "code";
pub(crate) const SECONDS_FILE: &str = "seconds";
pub(crate) const TIMES_FILE: &str = "times";
/// The files of a run's folder that its tests read and write: the digest of each test program, a line for each test
/// that passed, after its digest, and one for each that did not run again.
pub(crate) const TEST_DIGESTS: &str = "test_digests";
pub(crate) const PASSED_TESTS: &str = "passed_tests";
pub(crate) const REUSED_TESTS: &str = "reused_tests";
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
pub(crate) const REBASE: &str = "rebase";
pub(crate) const MOVE_FORWARD: [&str; 2] = ["merge", "--ff-only"];
pub(crate) const FILES_NOT_COMMITTED: [&str; 3] = ["status", "--porcelain", "--"];
pub(crate) const LIST_WORKTREES: [&str; 3] = [WORKTREE, "list", "--porcelain"];
/// How many of the numbers on a line of `git diff --numstat` count lines: those added and those removed.
pub(crate) const LINE_COUNTS: usize = 2;

/// The names in cargo-nextest's list of a test program's tests.
pub(crate) const LISTED_TESTS: &str = "testcases";
pub(crate) const LISTED_AS_IGNORED: &str = "ignored";
