// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The record of the window, by which a change is shown to change nothing a person sees, made of the code in the
//! folder the helper runs in: every window test's descriptions and engine requests, and the tours' picture of every
//! stop.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Stdio};

use llamatron_checks::command_line::MISUSED;
use llamatron_strings::named;
use llamatron_strings::text::fill;
use llamatron_ux::window::constants::{PICTURES_VARIABLE, RECORD_VARIABLE};

use crate::constants::records::{
    CARGO, DESCRIPTIONS, PICTURES, TESTS_LOG, TOURS, TOURS_LOG, WINDOW_TESTS,
};
use crate::text::{MSG_RECORDED, MSG_RECORD_FAILED};

/// A record of the code in the folder the helper runs in, into the folder named, which is made anew.
pub(crate) fn record_window(arguments: &[String]) -> ExitCode {
    let [folder] = arguments else {
        return ExitCode::from(MISUSED);
    };
    let folder = Path::new(folder);
    match record(folder) {
        Ok(None) => {
            let tests = file_names(&folder.join(DESCRIPTIONS)).len();
            let pictures = pictures(&folder.join(PICTURES)).len();
            println!("{}", sizes(MSG_RECORDED, tests, pictures));
            ExitCode::SUCCESS
        }
        Ok(Some(log)) => {
            let file = [(fill::FILE, log.display().to_string().into())];
            eprintln!("{}", named(MSG_RECORD_FAILED, &file));
            ExitCode::FAILURE
        }
        Err(problem) => {
            eprintln!("{}: {problem}", folder.display());
            ExitCode::FAILURE
        }
    }
}

/// A record made into a folder, made anew so that no file of an older record stays in it: the log of the run of tests
/// that failed, none where both passed.
fn record(folder: &Path) -> std::io::Result<Option<PathBuf>> {
    let folder = std::path::absolute(folder)?;
    let _ = fs::remove_dir_all(&folder);
    for part in [DESCRIPTIONS, PICTURES] {
        fs::create_dir_all(folder.join(part))?;
    }
    let helper = std::env::current_exe()?;
    let runs = [
        (
            Path::new(CARGO),
            &WINDOW_TESTS[..],
            RECORD_VARIABLE,
            DESCRIPTIONS,
            TESTS_LOG,
        ),
        (&helper, &TOURS[..], PICTURES_VARIABLE, PICTURES, TOURS_LOG),
    ];
    for (program, arguments, variable, part, log) in runs {
        let log = folder.join(log);
        let mut command = Command::new(program);
        command.args(arguments).env(variable, folder.join(part));
        if !is_recorded(&mut command, &log)? {
            return Ok(Some(log));
        }
    }
    Ok(None)
}

/// Whether a run of the tests passed, everything it printed written to its log.
fn is_recorded(command: &mut Command, log: &Path) -> std::io::Result<bool> {
    let file = fs::File::create(log)?;
    let errors = file.try_clone()?;
    let status = command
        .stdout(Stdio::from(file))
        .stderr(Stdio::from(errors))
        .status()?;
    Ok(status.success())
}

/// A message filled with a record's counts of tests and of pictures.
pub(crate) fn sizes(template: &str, tests: usize, pictures: usize) -> String {
    named(
        template,
        &[(fill::COUNT, tests.into()), (fill::TOTAL, pictures.into())],
    )
}

/// The names of the files in a folder; none where it cannot be read.
pub(crate) fn file_names(folder: &Path) -> BTreeSet<String> {
    let Ok(entries) = fs::read_dir(folder) else {
        return BTreeSet::new();
    };
    entries
        .flatten()
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .collect()
}

/// Every picture of a record, by its path inside the folder: one folder a tour, a picture a stop.
pub(crate) fn pictures(folder: &Path) -> BTreeSet<PathBuf> {
    file_names(folder)
        .into_iter()
        .flat_map(|tour| {
            file_names(&folder.join(&tour))
                .into_iter()
                .map(move |stop| Path::new(&tour).join(stop))
        })
        .collect()
}
