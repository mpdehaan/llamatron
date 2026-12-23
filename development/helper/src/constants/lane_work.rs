// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The commands that build, test, check, compare or land, which the hook refuses from a lane that is not open, and the
//! words that start another command.

use crate::shell_command::lane_work::{DoneWhen, LaneWork};

/// Every program that builds, tests, checks, compares or lands, with what it is given to do so: cargo's subcommands,
/// the makefiles' targets, each word standing for every one that starts with it, the scripts, and this tool.
pub(crate) const LANE_WORK: [LaneWork; 9] = [
    LaneWork::new(
        "cargo",
        DoneWhen::Given(&["build", "test", "run", "nextest", "check", "clippy"]),
    ),
    LaneWork::new(
        "make",
        DoneWhen::Given(&[
            "build",
            "run",
            "site",
            "demos",
            "test",
            "check",
            "land",
            "compare",
            "helper",
            "record-main",
            "measure-window",
            "page-for-tests",
            "dead-code",
            "push",
        ]),
    ),
    LaneWork::new("build.sh", DoneWhen::Always),
    LaneWork::new("build_window.sh", DoneWhen::Always),
    LaneWork::new("check_before_commit.sh", DoneWhen::Always),
    LaneWork::new("land.sh", DoneWhen::Always),
    LaneWork::new("record_main.sh", DoneWhen::Always),
    LaneWork::new("dead_code.sh", DoneWhen::Always),
    LaneWork::new("llamatron-helper", DoneWhen::RunsProgram),
];
/// The words that start the command after them: a shell handed a script, what times or outlasts one, and the words of
/// a shell's loops and conditions.
pub(crate) const LEADING_WORDS: [&str; 14] = [
    "sh", "bash", "zsh", "env", "time", "nohup", "exec", "if", "while", "until", "then", "else",
    "do", "!",
];
/// What ends a group of commands, read with the last word before it.
pub(crate) const ENDS_GROUP: char = ')';
