// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The helper's time-test, run as cargo-nextest runs it in the commit check: the test's own output and exit code, and
//! the line it records.

mod constants;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use self::constants::{
    ABORTED_CODE, ABORTING, ABORTS, BETWEEN_FIELDS, CORES, CORES_VARIABLE, DAY_START, FAILED,
    FAILING, FAILING_CODE, FAILS, GIT, HELPER, LISTED, LISTING, LISTING_CODE, ONE_TEST, OWN_CRATE,
    REPOSITORY_FOLDER, SAID, SAID_IN_ERRORS, SCRIPT_OPTION, SHELL, SHELL_NAME, STARTED_VARIABLE,
    TEST, TESTS_LIST, TEST_TIMES, TIME_OF_DAY, TIME_TEST,
};

/// The helper asked to time a script run in place of a test program, with the arguments cargo-nextest hands one.
#[cfg(test)]
fn time_test(script: &str, given: &[&str]) -> Command {
    let mut helper = Command::new(HELPER);
    helper.args([TIME_TEST, SHELL, SCRIPT_OPTION, script]);
    helper.args(given);
    helper.env_remove(STARTED_VARIABLE);
    helper.env_remove(CORES_VARIABLE);
    helper
}

/// A script run as one test on a day named for it, no other test's: the day, what the helper gave back, and what the
/// day's file then contains, which is removed.
#[cfg(test)]
fn run_and_record(name: &str, script: &str) -> (String, Output, String) {
    let day = format!("{DAY_START}-{name}-{}", std::process::id());
    let ran = time_test(script, &ONE_TEST)
        .env(STARTED_VARIABLE, format!("{day} {TIME_OF_DAY}"))
        .env(CORES_VARIABLE, CORES)
        .output()
        .expect("the helper runs");
    let file = main_checkout().join(TEST_TIMES).join(format!("{day}.tsv"));
    let recorded = fs::read_to_string(&file).expect("the day's file is written");
    fs::remove_file(&file).expect("the day's file is removed");
    (day, ran, recorded)
}

/// The main checkout, the folder that contains the repository every worktree shares, as git says.
#[cfg(test)]
fn main_checkout() -> PathBuf {
    let asked = Command::new(GIT)
        .current_dir(OWN_CRATE)
        .args(REPOSITORY_FOLDER)
        .output()
        .expect("git runs");
    let repository = String::from_utf8(asked.stdout).expect("a path");
    let folder = Path::new(repository.trim()).parent();
    folder.expect("a repository in a folder").to_path_buf()
}

#[test]
fn a_test_that_fails_still_fails_with_its_output_shown_and_its_time_is_recorded() {
    let (day, ran, recorded) = run_and_record(FAILS, FAILING);
    assert_eq!(ran.status.code(), Some(FAILING_CODE));
    assert_eq!(String::from_utf8_lossy(&ran.stdout), SAID);
    assert_eq!(String::from_utf8_lossy(&ran.stderr), SAID_IN_ERRORS);
    let fields: Vec<&str> = recorded.trim_end().split(BETWEEN_FIELDS).collect();
    let [started, _lane, program, test, clock, processor, cores] = fields[..] else {
        panic!("one line of seven fields: {recorded}");
    };
    assert_eq!(started, format!("{day} {TIME_OF_DAY}"));
    assert_eq!((program, test, cores), (SHELL_NAME, TEST, CORES));
    for seconds in [clock, processor] {
        assert!(seconds.parse::<f64>().is_ok(), "{recorded}");
    }
}

#[test]
fn a_test_that_a_signal_ends_fails_and_its_time_is_recorded() {
    let (_, ran, recorded) = run_and_record(ABORTS, ABORTING);
    assert_eq!(ran.status.code(), Some(ABORTED_CODE));
    assert!(recorded.contains(TEST), "{recorded}");
}

#[test]
fn a_program_asked_for_the_list_of_its_tests_gives_it_with_its_own_exit_code() {
    let ran = time_test(LISTING, &TESTS_LIST).output();
    let ran = ran.expect("the helper runs");
    assert_eq!(ran.status.code(), Some(LISTING_CODE));
    assert_eq!(String::from_utf8_lossy(&ran.stdout), LISTED);
}

#[test]
fn a_test_timed_with_nothing_said_of_the_checks_run_is_refused_naming_what_is_missing() {
    let ran = time_test(FAILING, &ONE_TEST).output();
    let ran = ran.expect("the helper runs");
    assert_eq!(ran.status.code(), Some(FAILED));
    assert!(String::from_utf8_lossy(&ran.stderr).contains(STARTED_VARIABLE));
}
