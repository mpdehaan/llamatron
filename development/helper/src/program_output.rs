// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What another program prints, or, where it fails, what it says of its failure.

use std::ffi::OsStr;
use std::path::Path;
use std::process::Command;

use crate::constants::shell_command::{FOLDER_OPTION, GIT};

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
