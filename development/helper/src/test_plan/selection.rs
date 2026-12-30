// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What a run of a stage of the test plan does for the files as they are now: each step with its command as it will
//! run, or why it is left out.

use std::path::{Path, PathBuf};
use std::process::{self, Command};
use std::time::SystemTime;
use std::{env, fs};

use super::plan::{placeholder, Plan, PlanStep};
use super::read_digests::ReadDigests;
use super::NEXTEST_CONFIG;
use crate::constants::shell_command::SCRATCH;
use crate::constants::subcommands::TIME_TEST;
use crate::constants::test_plan::{
    self as keys, ASKED_TESTS, ASKED_WORDS, RUST_COMPILER, TEST_THREADS,
};
use crate::program_output::{is_running, output_of};
use crate::recorded_passes::{
    has_every_test_passed, package_of, record_test_passes, recorded_pass, RUN_FOLDER,
};
use crate::records::{file_names, WindowRecord};
use crate::test_times::{problem_at, time_now, CORES, STARTED};
use crate::text::{MSG_NO_TEST_NEEDED, MSG_PASSED_BEFORE};

/// The start of the name of each run's folder in the scratch folder, and what is between the parts of the name.
const RUN_FOLDER_START: &str = "check_steps.";
const BETWEEN_PARTS: char = '_';

/// A run of a stage in a copy of the repository: its folder, which no other run writes into, and the passes it uses
/// and records, where it does.
pub(super) struct StageRun<'plan> {
    pub(super) plan: &'plan Plan,
    pub(super) stage: &'plan str,
    pub(super) top: &'plan Path,
    pub(super) folder: PathBuf,
    pub(super) passes: Option<UsedPasses<'plan>>,
}

/// What a run needs to use the passes recorded: the digests of what its steps and tests read, and the record of the
/// window that its tests make.
pub(super) struct UsedPasses<'plan> {
    pub(super) digests: ReadDigests<'plan>,
    pub(super) window: WindowRecord,
}

/// A step, its command as it runs or why it is left out, and the digest of what it reads, where its run uses the
/// passes recorded and the plan says what it reads.
pub(super) struct StepChoice<'plan> {
    pub(super) step: &'plan PlanStep,
    pub(super) command: Result<String, String>,
    pub(super) digest: Option<String>,
}

impl<'plan> StageRun<'plan> {
    /// A run that starts now and uses no pass recorded.
    pub(super) fn new(plan: &'plan Plan, stage: &'plan str, top: &'plan Path) -> Self {
        let now = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH);
        let seconds = now.unwrap_or_default().as_secs();
        let name = format!(
            "{RUN_FOLDER_START}{seconds}{BETWEEN_PARTS}{}",
            process::id()
        );
        StageRun {
            plan,
            stage,
            top,
            folder: top.join(SCRATCH).join(name),
            passes: None,
        }
    }

    /// The names of the packages and of the single test programs whose tests this run starts: in a run that uses the
    /// passes recorded, those of which some test has not passed on the files as they are now.
    pub(super) fn needed_programs(&self) -> Vec<&str> {
        self.passes
            .iter()
            .flat_map(|passes| passes.digests.of_test_programs())
            .filter(|(_, digest)| !has_every_test_passed(digest))
            .map(|(name, _)| name.as_str())
            .collect()
    }

    /// What each of some steps does for the files as they are now.
    pub(super) fn choose(
        &self,
        steps: Vec<&'plan PlanStep>,
    ) -> Result<Vec<StepChoice<'plan>>, String> {
        let tests = self.tests_to_run();
        let words = [
            (keys::FEATURES, self.plan.features.clone()),
            (keys::PROFILE, self.plan.profile.clone()),
            (keys::HELPER, helper_of(self.plan)),
            (keys::NEXTEST_CONFIG, NEXTEST_CONFIG.to_string()),
            (keys::TIME_EACH_TEST, self.test_timer()?),
            (keys::TESTS, tests.clone()),
            (keys::TAKE_PICTURES, self.picture_variable()),
        ];
        let mut choices = Vec::new();
        for step in steps {
            let passes = self.passes.as_ref();
            let digest = passes.map(|passes| passes.digests.of_step(step));
            let digest = digest.transpose()?.flatten();
            let passed = digest.as_deref().and_then(recorded_pass);
            let passed = passed.filter(|_| !self.has_pictures_to_take(step));
            let command = if let Some(passed) = passed {
                Err(format!("{MSG_PASSED_BEFORE}{passed}"))
            } else if step.is_given(keys::TESTS) && tests.is_empty() {
                Err(MSG_NO_TEST_NEEDED.to_string())
            } else {
                Ok(filled(step, &words))
            };
            choices.push(StepChoice {
                step,
                command,
                digest,
            });
        }
        Ok(choices)
    }

    /// Whether a step takes pictures of the window that the record needs and does not have.
    fn has_pictures_to_take(&self, step: &PlanStep) -> bool {
        let passes = self.passes.as_ref();
        step.is_given(keys::TAKE_PICTURES)
            && passes.is_some_and(|passes| passes.window.lacks_pictures())
    }

    /// The variable that gives the walks of the page the folder their pictures go into, where they take any.
    fn picture_variable(&self) -> String {
        let window = self.passes.as_ref().map(|passes| &passes.window);
        let taking = window.filter(|window| window.lacks_pictures());
        let variable = taking.map(|window| window.picture_variable(&self.folder));
        variable.unwrap_or_default()
    }

    /// The tests this run starts, as a filter of cargo-nextest: those with a word asked for in their names, or those of
    /// the programs with a test that has not passed; empty where there is none.
    fn tests_to_run(&self) -> String {
        let filters: Vec<String> = if self.stage == ASKED_TESTS {
            let words = asked_words();
            words.iter().map(|word| format!("test(~{word})")).collect()
        } else {
            let programs = self.needed_programs();
            programs
                .iter()
                .map(|program| program_filter(program))
                .collect()
        };
        filters.join(" | ")
    }

    /// The variables under which every test runs through the helper's time-test, which records how long it took, and
    /// that it passed: cargo's name for what starts a target's programs is made of this computer's own target.
    fn test_timer(&self) -> Result<String, String> {
        let compiler = output_of(Command::new(RUST_COMPILER).arg("-vV"))?;
        let target = compiler
            .lines()
            .find_map(|line| line.strip_prefix("host: "))
            .unwrap_or_default();
        let target = target.to_uppercase().replace(['-', '.'], "_");
        let started = time_now()?;
        let cores = env::var(TEST_THREADS).map_err(problem_at(TEST_THREADS))?;
        let helper = self.top.join(helper_of(self.plan));
        let runner = format!("{} {TIME_TEST}", helper.display());
        let folder = self.folder.display();
        Ok(format!(
            "'CARGO_TARGET_{target}_RUNNER={runner}' '{STARTED}={started}' {CORES}={cores} '{RUN_FOLDER}={folder}'"
        ))
    }
}

/// A step's command with each value that the helper works out in its place.
fn filled(step: &PlanStep, words: &[(&str, String)]) -> String {
    let command = step.command.clone();
    words.iter().fold(command, |command, (name, word)| {
        command.replace(&placeholder(name), word)
    })
}

/// The tests of a package, or of one test program by its own name, as a filter of cargo-nextest.
fn program_filter(name: &str) -> String {
    if package_of(name) == name {
        format!("package(={name})")
    } else {
        format!("binary_id(={name})")
    }
}

/// The words of the tests a person asks for.
pub(super) fn asked_words() -> Vec<String> {
    let words = env::var(ASKED_WORDS).unwrap_or_default();
    words.split_whitespace().map(str::to_string).collect()
}

/// llamatron-helper as the check builds it, from the top folder.
pub(super) fn helper_of(plan: &Plan) -> String {
    format!("src/target/{}/llamatron-helper", plan.profile)
}

/// Delete the folder of each run that has ended without deleting it, once the tests that passed in it on the files as
/// they are now are recorded.
pub(super) fn clean_left_folders(top: &Path, digests: &ReadDigests<'_>) -> Result<(), String> {
    let scratch = top.join(SCRATCH);
    for name in file_names(&scratch) {
        let process = name
            .strip_prefix(RUN_FOLDER_START)
            .and_then(|rest| rest.rsplit(BETWEEN_PARTS).next());
        if process.is_some_and(|process| !is_running(process)) {
            let folder = scratch.join(&name);
            record_test_passes(&folder, digests.of_test_programs())?;
            fs::remove_dir_all(&folder).map_err(problem_at(folder.display()))?;
        }
    }
    Ok(())
}
