// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The names a record of the window is made under: the folder of the records, a record's name, its folders and logs,
//! the commands that run the tests it records, and what its comparison leaves aside.

use crate::constants::subcommands::{RECORD_WINDOW, RUN};

/// The folder of the records in the main checkout.
pub(crate) const RECORDS: &str = "scratch/records";
/// The words of a record's name: whose code it is of, that this code had changes that were not committed, and the start
/// of the name of one that is being made.
pub(crate) const OF_MAIN: &str = "main";
pub(crate) const OF_BRANCH: &str = "branch";
pub(crate) const CHANGED: &str = "changed";
pub(crate) const UNFINISHED: &str = "unfinished";
/// A file that the system's file browser leaves in a folder a person opened.
pub(crate) const BROWSED: &str = ".DS_Store";
/// git's question for the newest commit of a branch or of the folder it is asked in, as short as a record's name says
/// it, and the name of the latter.
pub(crate) const SHORT_COMMIT: [&str; 2] = ["rev-parse", "--short=9"];
pub(crate) const HEAD: &str = "HEAD";
/// The files a record is made from, as git's paths: the code, the sets and the makefiles, but no document.
pub(crate) const RECORDED_FILES: [&str; 6] = [
    "src",
    "development",
    "examples",
    "Makefile",
    "Makefile.dev",
    ":!*.md",
];
/// What makes a record in another copy of the repository, by that copy's own makefile.
pub(crate) const MAKE_RECORD: [&str; 3] = ["-f", "Makefile.dev", RECORD_WINDOW];

/// A record's folders of descriptions and of pictures, and the logs of its two runs.
pub(crate) const DESCRIPTIONS: &str = "descriptions";
pub(crate) const PICTURES: &str = "pictures";
pub(crate) const TESTS_LOG: &str = "tests.log";
pub(crate) const TOURS_LOG: &str = "tours.log";
/// The window's tests, telling only of a failure, picked out of the whole workspace as the check runs its tests, so
/// that every crate is built with the features the check turns on and the check's build serves the record.
pub(crate) const CARGO: &str = "cargo";
pub(crate) const WINDOW_TESTS: [&str; 16] = [
    "nextest",
    "run",
    "--manifest-path",
    "src/Cargo.toml",
    "--workspace",
    "--features",
    "llamatron-ux-tauri/end-to-end",
    "-E",
    "package(llamatron-ux)",
    "--cargo-profile",
    "commit-check",
    "--cargo-quiet",
    "--status-level",
    "fail",
    "--final-status-level",
    "fail",
];
/// The step of the test plan that runs the tours beside the main paths.
pub(crate) const TOURS: [&str; 2] = [RUN, "tour_pictures"];
/// How far apart the web engine draws one color from run to run, in steps of a pixel's red, green and blue: it rounds a
/// tinted area's colors up in one run and down in the next.
pub(crate) const ROUNDED_BY: u8 = 1;
/// The file of the threads with no name, whose entries interleave from run to run.
pub(crate) const UNNAMED: &str = "unnamed.jsonl";
/// What a path in a description contains when the code ran in a worktree, up to the worktree's own name, and what the
/// comparison reads in its place, so that records of two worktrees compare.
pub(crate) const WORKTREES: &str = "scratch/worktrees/";
pub(crate) const WORKTREE: &str = "WORKTREE";
/// The path under which the comparison lists the number of a test's entries, and the most characters it prints of a
/// value.
pub(crate) const ENTRIES: &str = "entries";
pub(crate) const SHOWN_LENGTH: usize = 90;
