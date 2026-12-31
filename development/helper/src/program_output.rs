// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Another program run: what it prints, or, where it fails, what it says of its failure; and whether one still runs.

use std::ffi::OsStr;
use std::path::Path;
use std::process::Command;

use crate::constants::shell_command::{FOLDER_OPTION, GIT};
use crate::constants::test_plan::LIST_PROCESSES;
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
