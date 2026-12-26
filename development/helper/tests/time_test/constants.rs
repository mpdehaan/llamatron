// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The names and values the tests of the helper's time-test share.

/// The helper as this build made it, its subcommand tested, and the code it exits with where it fails.
pub(crate) const HELPER: &str = env!("CARGO_BIN_EXE_llamatron-helper");
pub(crate) const TIME_TEST: &str = "time-test";
pub(crate) const FAILED: i32 = 1;
/// git, this crate's folder, from which it finds the repository's own folder, and git's words that ask for it.
pub(crate) const GIT: &str = "git";
pub(crate) const OWN_CRATE: &str = env!("CARGO_MANIFEST_DIR");
pub(crate) const REPOSITORY_FOLDER: [&str; 3] =
    ["rev-parse", "--path-format=absolute", "--git-common-dir"];
/// The folder of the records inside the main checkout, and what parts a line's fields.
pub(crate) const TEST_TIMES: &str = "scratch/test_times";
pub(crate) const BETWEEN_FIELDS: char = '\t';
/// What the commit check says of its run: the variables, a time of day, and a count of cores. The day is each test's
/// own, before every day the check runs on, so that it is never one of the last days, which show-times shows.
pub(crate) const STARTED_VARIABLE: &str = "LLAMATRON_CHECK_STARTED";
pub(crate) const CORES_VARIABLE: &str = "LLAMATRON_CHECK_CORES";
pub(crate) const DAY_START: &str = "1970-01-01";
pub(crate) const TIME_OF_DAY: &str = "09:00:00";
pub(crate) const CORES: &str = "8";
/// The word that a test's own day is named with: of the test that fails, and of the one a signal ends.
pub(crate) const FAILS: &str = "fails";
pub(crate) const ABORTS: &str = "aborts";
/// A shell that runs a script in place of a test program, by its path and its name, and what cargo-nextest hands a test program: the test to run,
/// or the question for its tests.
pub(crate) const SHELL: &str = "/bin/sh";
pub(crate) const SHELL_NAME: &str = "sh";
pub(crate) const SCRIPT_OPTION: &str = "-c";
pub(crate) const TEST: &str = "tests::a_click_opens_a_menu";
pub(crate) const ONE_TEST: [&str; 4] = ["a_test_program", "--exact", TEST, "--nocapture"];
pub(crate) const TESTS_LIST: [&str; 4] = ["a_test_program", "--list", "--format", "terse"];
/// A test that fails as Rust's do, saying something in both outputs; one that a signal ends; and one that lists its
/// tests.
pub(crate) const FAILING: &str = "echo ran; echo it panicked >&2; exit 101";
pub(crate) const FAILING_CODE: i32 = 101;
pub(crate) const SAID: &str = "ran\n";
pub(crate) const SAID_IN_ERRORS: &str = "it panicked\n";
pub(crate) const ABORTING: &str = "kill -ABRT $$";
/// The code a shell gives a program that the signal ABRT, number 6, ended.
pub(crate) const ABORTED_CODE: i32 = 134;
pub(crate) const LISTING: &str = "echo 'a_click_opens_a_menu: test'; exit 3";
pub(crate) const LISTED: &str = "a_click_opens_a_menu: test\n";
pub(crate) const LISTING_CODE: i32 = 3;
