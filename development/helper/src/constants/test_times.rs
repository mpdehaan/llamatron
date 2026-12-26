// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The words a test's times are measured and recorded with: the system's time program and the names it prints, the
//! options of a test program, what the commit check says of its run, and the folders and files of the records.

/// The system's program that runs another and measures it, and its options that write every measure into a file.
pub(crate) const TIME: &str = "/usr/bin/time";
pub(crate) const MEASURES_INTO: [&str; 2] = ["-l", "-o"];
/// What that program prints after each time it measured: by the clock, and of the processor in the program and in the
/// system for it.
pub(crate) const CLOCK_TIME: &str = "real";
pub(crate) const PROCESSOR_TIMES: [&str; 2] = ["user", "sys"];
/// The options of a test program: the one that asks for the list of its tests, and the one before the test to run.
pub(crate) const LIST_OPTION: &str = "--list";
pub(crate) const EXACT_OPTION: &str = "--exact";
/// What cargo writes between a test program's name and the digest that ends its file's name.
pub(crate) const BEFORE_DIGEST: char = '-';
/// The variables development/scripts/check_before_commit.sh sets: when the check started, as a day and a time of day,
/// and how many tests it runs side by side.
pub(crate) const STARTED_VARIABLE: &str = "LLAMATRON_CHECK_STARTED";
pub(crate) const CORES_VARIABLE: &str = "LLAMATRON_CHECK_CORES";
/// What parts the day from the time of day.
pub(crate) const AFTER_DAY: char = ' ';
/// The folder of the records in the main checkout's scratch folder, the extension of each day's file, and the folder
/// inside it of what the time program writes of each test that is running.
pub(crate) const TEST_TIMES: &str = "test_times";
pub(crate) const RECORD_EXTENSION: &str = "tsv";
pub(crate) const RUNNING: &str = "running";
