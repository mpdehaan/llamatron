// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The names a record of the window is made under: its folders and logs, the commands that run the tests it records,
//! and what its comparison leaves aside.

use crate::constants::subcommands::RUN;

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
