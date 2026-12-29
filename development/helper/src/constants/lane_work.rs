// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The commands that build, test, check, compare or land, which the hook refuses from a lane that is not open, and the
//! words that start another command.

use crate::shell_command::lane_work::{DoneWhen, LaneWork};

/// Every program that builds, tests, checks, compares or lands, with what it is given to do so: cargo's subcommands,
/// the makefiles' targets, each word for every one that starts with it but `push`, which is one target, the scripts,
/// and the development tools.
pub(crate) const LANE_WORK: [LaneWork; 8] = [
    LaneWork::new(
        "cargo",
        DoneWhen::Given(&["build", "test", "run", "nextest", "check", "clippy"]),
    ),
    LaneWork::new(
        "make",
        DoneWhen::Given(&[
            "build",
            "run",
            "demos",
            "test",
            "check",
            "land",
            "compare",
            "record-",
            "measure-window",
            "show-style",
            "show-set-levels",
            "show-measures",
            "show-wizard",
            "show-headroom",
            "show-picture",
            "show-step",
        ]),
    ),
    LaneWork::new("make", DoneWhen::GivenExactly(&["push"])),
    LaneWork::new("build_app.sh", DoneWhen::Always),
    LaneWork::new("build_download.sh", DoneWhen::Always),
    LaneWork::new("dead_code.sh", DoneWhen::Always),
    LaneWork::new("llamatron-helper", DoneWhen::RunsProgram),
    LaneWork::new(
        "llamatron-analysis",
        DoneWhen::Given(&["compare", "generate", "record", "show"]),
    ),
];
/// The shells, which run the script or, by an option, the command line handed to them; and the letters of that option
/// and of the one that takes a value, such as `-o pipefail`, each alone or last in a group.
pub(crate) const SHELLS: [&str; 3] = ["sh", "bash", "zsh"];
pub(crate) const COMMAND_OPTION: char = 'c';
pub(crate) const VALUE_OPTION: char = 'o';
/// The words that start the command after them: what times, outlasts or only runs one, and the words of a shell's
/// loops, conditions and groups.
pub(crate) const LEADING_WORDS: [&str; 15] = [
    "env", "time", "nohup", "exec", "command", "sudo", "xargs", "if", "while", "until", "then",
    "else", "do", "!", "{",
];
/// The end of a Python script's name; every other script is read as a shell's.
pub(crate) const PYTHON_ENDING: &str = ".py";
/// What joins a line of a command to the next.
pub(crate) const LINE_JOIN: &str = "\\\n";
