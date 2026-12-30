// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The passes of the check's steps and tests, recorded in a file for each digest of what one reads, so that what has
//! passed on the same files does not run again: a step's file says when it passed and in which lane, and a test
//! program's names the tests that passed, and says where every one did.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};
use std::{env, fs};

use crate::constants::records::{DESCRIPTION_END, WINDOW_PACKAGE};
use crate::constants::test_plan::{PASSED_TESTS, TEST_DIGESTS};
use crate::records::{descriptions_folder, file_names};
use crate::test_times::{append_text, problem_at, time_now};
use crate::work_lanes::WorkLanes;

/// The folder of the record in the main checkout, which every lane's checks share, and how long a file of this record or
/// of that of the times stays.
const PASSES: &str = "scratch/check_passes";
const STAYS_FOR: Duration = Duration::from_hours(14 * 24);
/// The variable that gives a test the folder of the run that started it, and the one in which cargo-nextest gives it
/// the name of its test program.
pub(crate) const RUN_FOLDER: &str = "LLAMATRON_RUN_FOLDER";
const TEST_PROGRAM: &str = "NEXTEST_BINARY_ID";
/// What a test program's name has between its package and the rest, and a test's between its modules.
const AFTER_PACKAGE: &str = "::";
/// The line of a digest's file that says that every test of its program passed.
const EVERY_TEST: &str = "every test";

/// The package of a test program, by the name that cargo-nextest gives the program.
pub(crate) fn package_of(program: &str) -> &str {
    program
        .split_once(AFTER_PACKAGE)
        .map_or(program, |(package, _)| package)
}

/// When and in which lane a step passed, by the digest of what it reads; none where it did not.
pub(crate) fn recorded_pass(digest: &str) -> Option<String> {
    let recorded = recorded(digest);
    let first = recorded.lines().next();
    first.map(str::to_string)
}

/// Record that a step passed now.
pub(crate) fn record_pass(digest: &str) -> Result<(), String> {
    let lane = WorkLanes::lane_of_this_build();
    record(digest, &format!("{}, {lane}\n", time_now()?))
}

/// Record that every test of a program passed, by the digest of what it reads.
pub(crate) fn record_every_test(digest: &str) -> Result<(), String> {
    record(digest, &format!("{EVERY_TEST}\n"))
}

/// Whether every test of a program has passed, by the digest of what it reads.
pub(crate) fn has_every_test_passed(digest: &str) -> bool {
    recorded(digest).lines().any(|line| line == EVERY_TEST)
}

/// Remove what is recorded under a digest, so that its tests run again.
pub(crate) fn forget_passes(digest: &str) -> Result<(), String> {
    let file = passes_folder().join(digest);
    if file.exists() {
        fs::remove_file(&file).map_err(problem_at(file.display()))?;
    }
    Ok(())
}

/// Give the tests of a run the digest of each test program, in the run's folder, which is made where there is none.
pub(crate) fn write_test_digests(
    run_folder: &Path,
    digests: &BTreeMap<String, String>,
) -> Result<(), String> {
    let lines = digests
        .iter()
        .map(|(program, digest)| format!("{program} {digest}\n"));
    fs::create_dir_all(run_folder).map_err(problem_at(run_folder.display()))?;
    let file = run_folder.join(TEST_DIGESTS);
    fs::write(&file, lines.collect::<String>()).map_err(problem_at(file.display()))
}

/// Record the tests that passed in a run on the files that the digests given are of, and remove the files of the record
/// that are too old.
pub(crate) fn record_test_passes(
    run_folder: &Path,
    digests: &BTreeMap<String, String>,
) -> Result<(), String> {
    let mut passed: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    let lines = fs::read_to_string(run_folder.join(PASSED_TESTS)).unwrap_or_default();
    for (digest, test) in lines.lines().filter_map(|line| line.split_once(' ')) {
        passed.entry(digest).or_default().push(test);
    }
    passed.retain(|digest, _| digests.values().any(|current| current == digest));
    for (digest, tests) in passed {
        record(digest, &format!("{}\n", tests.join("\n")))?;
    }
    delete_old_files(&passes_folder())
}

/// A test that a run of the check starts, by its program's name and its own, with the digest of what its program reads.
pub(crate) struct RunningTest {
    run_folder: PathBuf,
    digest: String,
    program: String,
    test: String,
}

impl RunningTest {
    /// The test of a name, by the variables this program was started with; none where its run uses no recorded pass.
    pub(crate) fn from_variables(name: &str) -> Option<RunningTest> {
        let run_folder = PathBuf::from(env::var_os(RUN_FOLDER)?);
        let program = env::var(TEST_PROGRAM).ok()?;
        let digests = fs::read_to_string(run_folder.join(TEST_DIGESTS)).ok()?;
        let digest_of = |named: &str| {
            let mut lines = digests.lines().filter_map(|line| line.split_once(' '));
            lines.find_map(|(program, digest)| (program == named).then_some(digest))
        };
        let digest = digest_of(&program).or_else(|| digest_of(package_of(&program)))?;
        Some(RunningTest {
            digest: digest.to_string(),
            program,
            test: name.to_string(),
            run_folder,
        })
    }

    /// The test as the record names it.
    fn name(&self) -> String {
        format!("{} {}", self.program, self.test)
    }

    /// Whether the test has passed on what its program reads.
    pub(crate) fn has_passed(&self) -> bool {
        let name = self.name();
        recorded(&self.digest).lines().any(|test| test == name)
    }

    /// The folder that the test writes what the window describes into, where it is one of the window's, what an earlier
    /// run of it wrote there deleted.
    pub(crate) fn descriptions(&self) -> Result<Option<PathBuf>, String> {
        if package_of(&self.program) != WINDOW_PACKAGE {
            return Ok(None);
        }
        let folder = descriptions_folder(&self.digest);
        let file = self.test.replace(AFTER_PACKAGE, ".") + DESCRIPTION_END;
        let file = folder.join(file);
        if file.exists() {
            fs::remove_file(&file).map_err(problem_at(file.display()))?;
        }
        Ok(Some(folder))
    }

    /// Say that the test passed, which its run records at its end.
    pub(crate) fn add_pass(&self) -> Result<(), String> {
        let line = format!("{} {}\n", self.digest, self.name());
        append_text(&self.run_folder.join(PASSED_TESTS), &line)
    }
}

fn passes_folder() -> PathBuf {
    WorkLanes::of_this_build().main().join(PASSES)
}

/// What is recorded under a digest, empty where nothing is.
fn recorded(digest: &str) -> String {
    fs::read_to_string(passes_folder().join(digest)).unwrap_or_default()
}

fn record(digest: &str, lines: &str) -> Result<(), String> {
    let folder = passes_folder();
    fs::create_dir_all(&folder).map_err(problem_at(folder.display()))?;
    append_text(&folder.join(digest), lines)
}

/// Delete the files of a record that were last written longer ago than a file of a record stays.
pub(crate) fn delete_old_files(folder: &Path) -> Result<(), String> {
    for file in file_names(folder).iter().map(|name| folder.join(name)) {
        let written = fs::metadata(&file).and_then(|file| file.modified());
        let written = written.map_err(problem_at(file.display()))?;
        let age = SystemTime::now().duration_since(written);
        if age.unwrap_or_default() > STAYS_FOR {
            fs::remove_file(&file).map_err(problem_at(file.display()))?;
        }
    }
    Ok(())
}
