// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The commands that build, test, check, compare or land, which the hook refuses from a lane that is not open, and the
//! programs and words that start another command.

use crate::constants::shell_command::INTERPRETERS;
use crate::shell_command::lane_work::{DoneWhen, LaneWork};
use crate::shell_command::started_commands::{CommandStarter, Started};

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
/// Every program and word of the shell that starts another command: the words of its loops, conditions and groups, and
/// the `-` that env takes for no variables; the programs that run a command, each with its options that take a value;
/// the interpreters and the shells, which run a script; and `eval`.
pub(crate) const STARTERS: [CommandStarter; 10] = [
    CommandStarter::new(
        &[
            "if", "while", "until", "then", "else", "do", "!", "{", "-", "nohup", "command",
        ],
        &[],
        Started::WordsAfter(0),
    ),
    CommandStarter::new(
        &["env"],
        &["-u", "--unset", "-C", "--chdir", "-P"],
        Started::WordsAfter(0),
    ),
    CommandStarter::new(&["exec"], &["-a"], Started::WordsAfter(0)),
    CommandStarter::new(&["time"], &["-o"], Started::WordsAfter(0)),
    CommandStarter::new(&["sudo"], &["-u", "-g"], Started::WordsAfter(0)),
    CommandStarter::new(
        &["xargs"],
        &["-E", "-I", "-J", "-L", "-n", "-P", "-R", "-s"],
        Started::WordsAfter(0),
    ),
    CommandStarter::new(
        &["timeout"],
        &["-k", "--kill-after", "-s", "--signal"],
        Started::WordsAfter(1),
    ),
    CommandStarter::new(&INTERPRETERS, &[], Started::WordsAfter(0)),
    CommandStarter::new(&["sh", "bash", "zsh"], &["-o"], Started::LineOrScript),
    CommandStarter::new(&["eval"], &[], Started::JoinedWords),
];
/// The letter of the option that hands a shell a command line, alone or in a group.
pub(crate) const COMMAND_OPTION: char = 'c';
/// The end of a Python script's name; every other script is read as a shell's.
pub(crate) const PYTHON_ENDING: &str = ".py";
/// What joins a line of a command to the next.
pub(crate) const LINE_JOIN: &str = "\\\n";
