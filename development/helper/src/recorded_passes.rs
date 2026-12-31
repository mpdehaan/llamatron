// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The passes of the check's steps and tests, recorded in a file for each digest of what one reads, so that what has
//! passed on the same files does not run again: a step's file says when it passed and in which lane, and a test
//! program's names the tests that passed, and says where every one did.

use std::collections::{BTreeMap, BTreeSet};
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};
use std::{env, fs};

use crate::constants::check_runs::PASSES;
use crate::constants::records::{
    DESCRIPTIONS_OF_RUN, DESCRIPTION_END, TOURS_PROGRAM, WINDOW_PACKAGE,
};
use crate::constants::test_plan::{TEST_DIGESTS, TEST_LIST};
use crate::records::file_names;
use crate::shared_records::SharedRecords;
use crate::test_results::{TestOutcome, TestResult};
use crate::test_times::{append_text, problem_at, time_now};
use crate::work_lanes::WorkLanes;

/// How long a file of the passes or of the times stays.
const STAYS_FOR: Duration = Duration::from_hours(14 * 24);
/// The variable that gives a step or a test the folder of the run that started it, and the one in which cargo-nextest
/// gives a test the name of its program.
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

/// Whether every test of a program has passed, by the digest of what it reads.
pub(crate) fn has_every_test_passed(digest: &str) -> bool {
    recorded(digest).lines().any(|line| line == EVERY_TEST)
}

/// Remove what is recorded under a digest, so that its tests run again.
pub(crate) fn forget_passes(digest: &str) -> Result<(), String> {
    delete_if_there(&passes_folder().join(digest))
}

/// The digests of what the test programs of a run read, by the name of a package or of a single program.
pub(crate) struct RunDigests(BTreeMap<String, String>);

impl RunDigests {
    /// The digests that the run wrote; none where it uses no recorded pass.
    fn from_run_folder(run_folder: &Path) -> Option<RunDigests> {
        let written = fs::read_to_string(run_folder.join(TEST_DIGESTS)).ok()?;
        let lines = written.lines().filter_map(|line| line.split_once(' '));
        let named = lines.map(|(program, digest)| (program.to_string(), digest.to_string()));
        Some(RunDigests(named.collect()))
    }

    /// Write digests in a run's folder, which is made where there is none.
    pub(crate) fn write(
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

    /// The digest of a program: its own, or else its package's.
    fn of_program(&self, program: &str) -> Option<&str> {
        let own = self.0.get(program);
        let digest = own.or_else(|| self.0.get(package_of(program)));
        digest.map(String::as_str)
    }
}

/// A test that the check runs: its program and its own name.
pub(crate) struct CheckedTest {
    pub(crate) program: String,
    pub(crate) name: String,
}

/// Write the list of all the tests there are into the folder of the run that started this program, by which the run
/// decides whether every test of a program has passed; those that have not passed on the files as they are now. None
/// outside a run.
pub(crate) fn list_tests(tests: Vec<CheckedTest>) -> Result<Option<Vec<CheckedTest>>, String> {
    let run_folder = env::var_os(RUN_FOLDER).map(PathBuf::from);
    let Some((folder, digests)) =
        run_folder.and_then(|folder| Some((folder.clone(), RunDigests::from_run_folder(&folder)?)))
    else {
        return Ok(None);
    };
    let mut lines = String::new();
    let mut passed: BTreeMap<String, String> = BTreeMap::new();
    let mut to_run = Vec::new();
    for test in tests {
        let digest = digests.of_program(&test.program).unwrap_or_default();
        let named = format!("{} {}", test.program, test.name);
        lines.push_str(&format!("{digest} {named}\n"));
        let of_program = passed
            .entry(digest.to_string())
            .or_insert_with(|| recorded(digest));
        if !of_program.lines().any(|line| line == named) {
            to_run.push(test);
        }
    }
    let file = folder.join(TEST_LIST);
    fs::write(&file, lines).map_err(problem_at(file.display()))?;
    Ok(Some(to_run))
}

/// Record the tests that passed in a run on the files that the digests given are of; and each program of which every
/// test in the run's list has passed, in this run or before.
pub(crate) fn record_test_passes(
    results: &[TestResult],
    run_folder: &Path,
    digests: &BTreeMap<String, String>,
) -> Result<(), String> {
    let mut passed: BTreeMap<&str, String> = BTreeMap::new();
    for result in results {
        if result.outcome == TestOutcome::Passed {
            let lines = passed.entry(&result.digest).or_default();
            lines.push_str(&format!("{}\n", result.test));
        }
    }
    passed.retain(|digest, _| digests.values().any(|current| current == digest));
    for (digest, tests) in passed {
        record(digest, &tests)?;
    }
    record_complete_programs(run_folder, digests)?;
    delete_old_files(&passes_folder())
}

/// Where the run wrote no list of the tests, no program counts as complete.
fn record_complete_programs(
    run_folder: &Path,
    digests: &BTreeMap<String, String>,
) -> Result<(), String> {
    let Ok(list) = fs::read_to_string(run_folder.join(TEST_LIST)) else {
        return Ok(());
    };
    for digest in digests.values() {
        let recorded = recorded(digest);
        let passed: BTreeSet<&str> = recorded.lines().collect();
        let mut tests = list
            .lines()
            .filter_map(|line| line.strip_prefix(digest.as_str())?.strip_prefix(' '));
        if !passed.contains(EVERY_TEST) && tests.all(|test| passed.contains(test)) {
            record(digest, &format!("{EVERY_TEST}\n"))?;
        }
    }
    Ok(())
}

/// A test that a run of the check starts, by its program's name and its own, with the digest of what its program reads.
pub(crate) struct RunningTest {
    run_folder: PathBuf,
    digest: String,
    test: CheckedTest,
}

impl RunningTest {
    /// The test of a name, by the variables this program was started with; none where its run uses no recorded pass.
    pub(crate) fn from_variables(name: &str) -> Option<RunningTest> {
        let run_folder = PathBuf::from(env::var_os(RUN_FOLDER)?);
        let program = env::var(TEST_PROGRAM).ok()?;
        let digests = RunDigests::from_run_folder(&run_folder)?;
        Some(RunningTest {
            digest: digests.of_program(&program)?.to_string(),
            test: CheckedTest {
                program,
                name: name.to_string(),
            },
            run_folder,
        })
    }

    pub(crate) fn test(&self) -> &CheckedTest {
        &self.test
    }

    /// The test as the record names it.
    fn name(&self) -> String {
        format!("{} {}", self.test.program, self.test.name)
    }

    /// Whether the test has passed on what its program reads.
    pub(crate) fn has_passed(&self) -> bool {
        let name = self.name();
        recorded(&self.digest).lines().any(|test| test == name)
    }

    /// The folder of its run that the test writes what the window describes into, where it is one of the window's.
    pub(crate) fn make_descriptions_folder(&self) -> Result<Option<PathBuf>, String> {
        if package_of(&self.test.program) != WINDOW_PACKAGE {
            return Ok(None);
        }
        let folder = self.run_folder.join(DESCRIPTIONS_OF_RUN);
        fs::create_dir_all(&folder).map_err(problem_at(folder.display()))?;
        Ok(Some(folder))
    }

    /// Move what the window described in the test that has ended into the record. Two copies of the repository may run
    /// one test on the same files at once: the file of a test comes into the record whole, never while it is written.
    pub(crate) fn save_descriptions(&self) -> Result<(), String> {
        let file = self.test.name.replace(AFTER_PACKAGE, ".") + DESCRIPTION_END;
        let written = self.run_folder.join(DESCRIPTIONS_OF_RUN).join(&file);
        if !written.exists() {
            return Ok(());
        }
        let records = SharedRecords::of_this_build();
        let saved = records.descriptions(&self.digest).join(file);
        fs::rename(written, &saved).map_err(problem_at(saved.display()))
    }

    /// The folder that the test saves its pictures into, where it is a tour and the run takes pictures.
    pub(crate) fn pictures(&self) -> Option<PathBuf> {
        let folder = SharedRecords::of_this_build().pictures(&self.digest);
        (self.test.program == TOURS_PROGRAM && folder.exists()).then_some(folder)
    }

    /// Say how the test ended, which its run records at its end.
    pub(crate) fn add_result(&self, outcome: TestOutcome) -> Result<(), String> {
        let result = TestResult {
            digest: self.digest.clone(),
            outcome,
            test: self.name(),
        };
        result.add_to(&self.run_folder)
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
        // Another check may have deleted a file since the names were read.
        let Ok(written) = fs::metadata(&file).and_then(|file| file.modified()) else {
            continue;
        };
        let age = SystemTime::now().duration_since(written);
        if age.unwrap_or_default() > STAYS_FOR {
            delete_if_there(&file)?;
        }
    }
    Ok(())
}

fn delete_if_there(file: &Path) -> Result<(), String> {
    match fs::remove_file(file) {
        Err(problem) if problem.kind() == ErrorKind::NotFound => Ok(()),
        deleted => deleted.map_err(problem_at(file.display())),
    }
}
