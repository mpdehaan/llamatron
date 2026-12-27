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
pub(crate) const PLAN: [&str; 7] = [
    CHECKED_FILES,
    FEATURES,
    STAGES,
    STEPS,
    TEST_GROUPS,
    SHARING_THREADS,
    RUN_BY_HAND,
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
pub(crate) const ONLY_WHEN_CHANGED: &str = "only_when_changed";
pub(crate) const OR_WHEN_MISSING: &str = "or_when_missing";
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
    ONLY_WHEN_CHANGED,
    OR_WHEN_MISSING,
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

/// The stage that a landing runs, and the stage whose steps run by their names.
pub(crate) const LAND: &str = "land";
pub(crate) const BY_HAND: &str = "by_hand";

/// The landing's lock, a folder in the main checkout's scratch folder; the file in it that names the landing that has
/// it, by its branch and its process; and the folder beside it that lets one landing at a time ask whether that process
/// still runs.
pub(crate) const LOCK: &str = "landing_lock";
pub(crate) const OWNER: &str = "owner";
pub(crate) const TAKING_OVER: &str = "landing_lock_taking_over";

/// The endings of the files that save a step's exit code and its seconds, beside its output, and of the one that the
/// system's time program writes while the step runs.
pub(crate) const CODE_FILE: &str = "code";
pub(crate) const SECONDS_FILE: &str = "seconds";
pub(crate) const TIMES_FILE: &str = "times";

pub(crate) const MAKE: &str = "make";
pub(crate) const RUST_COMPILER: &str = "rustc";
pub(crate) const DATE: &str = "date";
pub(crate) const LIST_PROCESSES: &str = "ps";

/// The words of git's commands.
pub(crate) const DIFF: &str = "diff";
pub(crate) const REBASE: &str = "rebase";
pub(crate) const MOVE_FORWARD: [&str; 2] = ["merge", "--ff-only"];
pub(crate) const FILES_NOT_COMMITTED: [&str; 3] = ["status", "--porcelain", "--"];
pub(crate) const LIST_WORKTREES: [&str; 3] = [WORKTREE, "list", "--porcelain"];
/// How many of the numbers on a line of `git diff --numstat` count lines: those added and those removed.
pub(crate) const LINE_COUNTS: usize = 2;

/// cargo's description of the workspace, and the names in it that the choice of tests reads.
pub(crate) const WORKSPACE_DESCRIPTION: [&str; 6] = [
    "metadata",
    "--manifest-path",
    "src/Cargo.toml",
    "--no-deps",
    "--format-version",
    "1",
];
pub(crate) const PACKAGES: &str = "packages";
pub(crate) const PACKAGE_NAME: &str = "name";
pub(crate) const PACKAGE_MANIFEST: &str = "manifest_path";
pub(crate) const DEPENDENCIES: &str = "dependencies";
pub(crate) const DEPENDENCY_PATH: &str = "path";

/// The names in cargo-nextest's list of a test program's tests.
pub(crate) const LISTED_TESTS: &str = "testcases";
pub(crate) const LISTED_AS_IGNORED: &str = "ignored";
