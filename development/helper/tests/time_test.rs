// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The helper's time-test, run as cargo-nextest runs it in the check, a shell's script in place of a test program.

use std::path::Path;
use std::process::Command;
use std::{fs, process};

const STARTED: &str = "LLAMATRON_CHECK_STARTED";

/// The helper asked to time a script on a day of this process's own, before every day the check runs on.
#[cfg(test)]
fn time_test(script: &str, option: &str) -> Command {
    let mut helper = Command::new(env!("CARGO_BIN_EXE_llamatron-helper"));
    helper.args(["time-test", "/bin/sh", "-c", script, "a-test-program"]);
    helper.args([option, "tests::a_click"]);
    helper.env(STARTED, format!("1970-01-01-{} 09:00:00", process::id()));
    let cores: u32 = 8;
    helper.env("LLAMATRON_CHECK_CORES", cores.to_string());
    helper
}

#[test]
fn a_test_that_fails_still_fails_with_its_output_shown_and_its_time_is_recorded() {
    let ran = time_test("echo ran; echo it panicked >&2; exit 101", "--exact").output();
    let ran = ran.expect("the helper runs");
    let shown = [&ran.stdout[..], &ran.stderr[..]];
    assert_eq!(shown, [&b"ran\n"[..], b"it panicked\n"]);
    let failed = 101;
    assert_eq!(ran.status.code(), Some(failed));
    let folders = Path::new(env!("CARGO_MANIFEST_DIR")).ancestors();
    let records = folders.map(|folder| folder.join("scratch/test_times"));
    let record = records.filter(|folder| folder.is_dir()).last();
    let day = format!("1970-01-01-{}", process::id());
    let file = record.expect("a record").join(format!("{day}.tsv"));
    let line = fs::read_to_string(&file).expect("the day's file is written");
    fs::remove_file(&file).expect("the day's file is removed");
    assert!(line.starts_with(&format!("{day} 09:00:00\t")), "{line}");
    assert!(line.contains("\tsh\ttests::a_click\t0."), "{line}");
    assert!(line.ends_with("\t8\n"), "{line}");
}

#[test]
fn a_program_asked_for_the_list_of_its_tests_gives_it() {
    let ran = time_test("echo 'a_click: test'", "--list").output();
    assert_eq!(ran.expect("the helper runs").stdout, b"a_click: test\n");
}

#[test]
fn a_test_timed_outside_the_check_is_refused_naming_the_variable_that_is_missing() {
    let ran = time_test("exit 0", "--exact").env_remove(STARTED).output();
    let ran = ran.expect("the helper runs");
    assert!(!ran.status.success());
    assert!(String::from_utf8_lossy(&ran.stderr).starts_with(STARTED));
}
