// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Another program run: what it prints, or, where it fails, what it says of its failure; whether one still runs; and
//! the end of those this one started.

use std::ffi::OsStr;
use std::path::Path;
use std::process::{self, Command};

use crate::constants::shell_command::{FOLDER_OPTION, GIT};
use crate::constants::test_plan::{END_PROCESSES, EVERY_PROCESS_AND_PARENT, LIST_PROCESSES};
use crate::test_times::problem_at;
use crate::text::ERR_PROGRAM_FAILED;

/// Run a program whose output shows as it comes; an error where it fails.
pub(crate) fn run_shown(command: &mut Command) -> Result<(), String> {
    let program = command.get_program().to_string_lossy().into_owned();
    let status = command.status().map_err(problem_at(&program))?;
    let failed = || format!("{program}{ERR_PROGRAM_FAILED}");
    status.success().then_some(()).ok_or_else(failed)
}

/// Whether a process still runs, by its number.
pub(crate) fn is_running(process: &str) -> bool {
    output_of(Command::new(LIST_PROCESSES).args(["-p", process])).is_ok()
}

/// Ask every process that this one started, and those that they started, to end.
pub(crate) fn end_started_processes() -> Result<(), String> {
    let listed = output_of(Command::new(LIST_PROCESSES).args(EVERY_PROCESS_AND_PARENT))?;
    let pairs: Vec<(&str, &str)> = listed
        .lines()
        .filter_map(|line| line.trim().split_once(' '))
        .map(|(process, parent)| (process, parent.trim()))
        .collect();
    let own = process::id().to_string();
    let mut started = vec![own.as_str()];
    let mut read = 0;
    while let Some(parent) = started.get(read).copied() {
        let children = pairs.iter().filter(|(_, other)| *other == parent);
        started.extend(children.map(|(process, _)| *process));
        read += 1;
    }
    // One that has ended by itself meanwhile is no problem, and `kill` still ends the others.
    let _ = output_of(Command::new(END_PROCESSES).args(&started[1..]));
    Ok(())
}

/// What a program prints, without the space around it; where it cannot be started or fails, what it says of it: its
/// errors, or what it prints where it gives none, as git does where nothing named has changed.
pub(crate) fn output_of(command: &mut Command) -> Result<String, String> {
    let program = command.get_program().to_string_lossy().into_owned();
    let ran = command
        .output()
        .map_err(|problem| format!("{program}: {problem}"))?;
    let said = |bytes: &[u8]| String::from_utf8_lossy(bytes).trim().to_string();
    if ran.status.success() {
        Ok(said(&ran.stdout))
    } else if ran.stderr.is_empty() {
        Err(said(&ran.stdout))
    } else {
        Err(said(&ran.stderr))
    }
}

/// What git prints, run in a folder.
pub(crate) fn git<A: AsRef<OsStr>>(folder: &Path, arguments: &[A]) -> Result<String, String> {
    let mut command = Command::new(GIT);
    command.arg(FOLDER_OPTION).arg(folder).args(arguments);
    output_of(&mut command)
}
