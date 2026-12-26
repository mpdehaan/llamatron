// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A test program run with its times measured and recorded, its output and its exit code given back as they are: what
//! cargo-nextest runs each test through in the commit check.

use std::fs;
use std::io::Write;
use std::os::unix::process::{CommandExt, ExitStatusExt};
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, ExitStatus};

use super::recorded::{program_name, CheckRun, MeasuredTime, TestTime, TestTimeError};
use crate::constants::test_times::{
    EXACT_OPTION, LIST_OPTION, MEASURES_INTO, RUNNING, TEST_TIMES, TIME,
};
use crate::constants::worktrees::MAIN_BRANCH;
use crate::open_lanes::WorkLanes;
use crate::text::ERR_TIME_TEST_ARGUMENTS;
use crate::MISUSED;

/// What a shell adds to a signal's number for the exit code of a program that the signal ended.
const SIGNAL_EXIT: i32 = 128;

/// Run a test program with its arguments, and record the times of the one test they name; a program asked for the list
/// of its tests, or given no test's name, runs alone.
pub(crate) fn time_test(arguments: &[String]) -> ExitCode {
    let [program, given @ ..] = arguments else {
        eprintln!("{ERR_TIME_TEST_ARGUMENTS}");
        return ExitCode::from(MISUSED);
    };
    let ran = match tested_name(given) {
        Some(test) => run_measured(program, given, test),
        None => Err(run_alone(program, given)),
    };
    ran.unwrap_or_else(|problem| {
        eprintln!("{}", problem.message());
        ExitCode::FAILURE
    })
}

/// The test a test program's arguments name; None where they ask for the list of its tests, or name no test.
fn tested_name(given: &[String]) -> Option<&str> {
    if given.iter().any(|argument| argument == LIST_OPTION) {
        return None;
    }
    let mut after_exact = given.iter().skip_while(|word| *word != EXACT_OPTION);
    after_exact.nth(1).map(String::as_str)
}

/// Turn this process into the program, so that its output and its end are the program's own; it returns only where the
/// program could not start, with the reason.
fn run_alone(program: &str, given: &[String]) -> TestTimeError {
    let problem = Command::new(program).args(given).exec();
    TestTimeError::File(PathBuf::from(program), problem)
}

/// Run a test through the system's time program and record its times; the test's own exit code. Where the times of a
/// test that ran cannot be recorded, it says why, and the exit code is still the test's.
fn run_measured(program: &str, given: &[String], test: &str) -> Result<ExitCode, TestTimeError> {
    let lanes = WorkLanes::of_this_build();
    let own_lane = lanes.lane_of(Path::new(env!("CARGO_MANIFEST_DIR")));
    let run = CheckRun::from_environment(own_lane.unwrap_or_else(|| MAIN_BRANCH.to_string()))?;
    let folder = lanes.scratch().join(TEST_TIMES);
    let running = folder.join(RUNNING);
    let measures = running.join(std::process::id().to_string());
    fs::create_dir_all(&running).map_err(|problem| TestTimeError::File(running, problem))?;
    let ended = Command::new(TIME)
        .args(MEASURES_INTO)
        .arg(&measures)
        .arg(program)
        .args(given)
        .status()
        .map_err(|problem| TestTimeError::File(PathBuf::from(TIME), problem))?;
    let recorded = take_measures(&measures).and_then(|time| {
        let measured = TestTime {
            run,
            program: program_name(Path::new(program)),
            test: test.to_string(),
            time,
        };
        append_line(&folder, &measured)
    });
    if let Err(problem) = recorded {
        eprintln!("{}", problem.message());
    }
    Ok(exit_code(ended))
}

/// The times the time program wrote into a file, which is then removed.
fn take_measures(measures: &Path) -> Result<MeasuredTime, TestTimeError> {
    let in_file = |problem| TestTimeError::File(measures.to_path_buf(), problem);
    let written = fs::read_to_string(measures).map_err(in_file)?;
    fs::remove_file(measures).map_err(in_file)?;
    MeasuredTime::from_time_program(&written)
        .ok_or_else(|| TestTimeError::Unmeasured(measures.to_path_buf()))
}

/// Add a test's line to its day's file in one write, so that the lines of tests that end together stay whole.
fn append_line(folder: &Path, measured: &TestTime) -> Result<(), TestTimeError> {
    let file = measured.run.file(folder);
    let opened = fs::OpenOptions::new().create(true).append(true).open(&file);
    opened
        .and_then(|mut lines| lines.write_all(measured.to_line().as_bytes()))
        .map_err(|problem| TestTimeError::File(file, problem))
}

/// The exit code of a program that ended, or, where a signal ended it, the one a shell gives it.
fn exit_code(ended: ExitStatus) -> ExitCode {
    let signal = ended.signal().unwrap_or_default();
    let code = ended.code().unwrap_or(SIGNAL_EXIT + signal);
    ExitCode::from(u8::try_from(code).unwrap_or(u8::MAX))
}
