// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What a stage of the test plan runs for the files as they are now: each step with its command as it will run, or why
//! it is left out.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::{self, Command};
use std::time::SystemTime;
use std::{env, fs};

use super::needed_tests::{asked_words, named_with, needed_by, EVERY_TEST};
use super::plan::{placeholder, ChangedFiles, Plan, PlanStep, Stage};
use super::read_digests::ReadDigests;
use super::NEXTEST_CONFIG;
use crate::constants::shell_command::SCRATCH;
use crate::constants::subcommands::TIME_TEST;
use crate::constants::test_plan::{self as keys, DIFF, RUST_COMPILER, TEST_THREADS};
use crate::constants::worktrees::MAIN_BRANCH;
use crate::program_output::{git, output_of};
use crate::recorded_passes::{recorded_pass, RUN_FOLDER};
use crate::test_times::{problem_at, time_now, CORES, STARTED};
use crate::text::{MSG_NO_TEST_NEEDED, MSG_PASSED_BEFORE};

/// The start of the name of each run's folder in the scratch folder.
const RUN_FOLDER_START: &str = "check_steps.";

/// A run of a stage in a copy of the repository: its folder, which no other run writes into, and the digests of what
/// its steps and tests read, where it uses the passes recorded.
pub(super) struct StageRun<'plan> {
    pub(super) plan: &'plan Plan,
    pub(super) stage: &'plan Stage,
    pub(super) top: &'plan Path,
    pub(super) folder: PathBuf,
    pub(super) digests: Option<ReadDigests<'plan>>,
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
    pub(super) fn new(plan: &'plan Plan, stage: &'plan Stage, top: &'plan Path) -> Self {
        let now = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH);
        let seconds = now.unwrap_or_default().as_secs();
        let name = format!("{RUN_FOLDER_START}{seconds}_{}", process::id());
        StageRun {
            plan,
            stage,
            top,
            folder: top.join(SCRATCH).join(name),
            digests: None,
        }
    }

    /// What each of some steps does for the files as they are now.
    pub(super) fn choose(
        &self,
        steps: Vec<&'plan PlanStep>,
    ) -> Result<Vec<StepChoice<'plan>>, String> {
        let StageRun { plan, stage, .. } = self;
        let changed = changed_files(plan, stage, self.top)?;
        let tests = tests_to_run(plan, stage, &changed, &asked_words());
        let words = [
            (keys::FEATURES, plan.features.clone()),
            (keys::PROFILE, stage.profile.clone()),
            (keys::HELPER, helper_of(stage)),
            (keys::NEXTEST_CONFIG, NEXTEST_CONFIG.to_string()),
            (keys::TIME_EACH_TEST, self.test_timer()?),
            (keys::TESTS, tests.clone().unwrap_or_default()),
        ];
        let command_of = |step: &PlanStep| {
            if tests.is_none() && step.command.contains(&placeholder(keys::TESTS)) {
                return Err(MSG_NO_TEST_NEEDED.to_string());
            }
            let must_pass = (
                keys::TESTS_THAT_MUST_PASS,
                step.tests_that_must_pass.join(" "),
            );
            let filled = words.iter().chain([&must_pass]);
            Ok(filled.fold(step.command.clone(), |command, (name, word)| {
                command.replace(&placeholder(name), word)
            }))
        };
        let mut choices = Vec::new();
        for step in steps {
            let digest = self.digests.as_ref().map(|digests| digests.of_step(step));
            let digest = digest.transpose()?.flatten();
            let command = match digest.as_deref().and_then(recorded_pass) {
                Some(passed) => Err(format!("{MSG_PASSED_BEFORE}{passed}")),
                None => command_of(step),
            };
            choices.push(StepChoice {
                step,
                command,
                digest,
            });
        }
        Ok(choices)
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
        let helper = self.top.join(helper_of(self.stage));
        let runner = format!("{} {TIME_TEST}", helper.display());
        let folder = self.folder.display();
        Ok(format!(
            "'CARGO_TARGET_{target}_RUNNER={runner}' '{STARTED}={started}' {CORES}={cores} '{RUN_FOLDER}={folder}'"
        ))
    }
}

/// llamatron-helper as a stage's profile builds it, from the top folder.
pub(super) fn helper_of(stage: &Stage) -> String {
    format!("src/target/{}/llamatron-helper", stage.profile)
}

/// The checked files a stage takes as changed: every one, or those that differ from where the branch left main,
/// committed or not.
fn changed_files(plan: &Plan, stage: &Stage, top: &Path) -> Result<Vec<String>, String> {
    let list = |arguments: &[&str]| {
        let checked = plan.checked_files.iter().map(String::as_str);
        git(
            top,
            &arguments
                .iter()
                .copied()
                .chain(["--"])
                .chain(checked)
                .collect::<Vec<_>>(),
        )
    };
    let files = if stage.changed_files == ChangedFiles::Every {
        list(&["ls-files"])?
    } else {
        let left_main = git(top, &["merge-base", "HEAD", MAIN_BRANCH])?;
        let untracked = list(&["ls-files", "--others", "--exclude-standard"])?;
        [list(&[DIFF, "--name-only", &left_main])?, untracked].join("\n")
    };
    let files: BTreeSet<&str> = files.lines().filter(|file| !file.is_empty()).collect();
    Ok(files.into_iter().map(str::to_string).collect())
}

/// The tests a stage runs, as a filter of cargo-nextest: those the files changed need, without the groups that other
/// stages alone run, and each whose name contains a word asked for; none where there is no such test.
fn tests_to_run(
    plan: &Plan,
    stage: &Stage,
    changed: &[String],
    asked: &[String],
) -> Option<String> {
    let needed = match stage.changed_files {
        ChangedFiles::Every => Some(EVERY_TEST.to_string()),
        ChangedFiles::SinceMain => needed_by(changed, &plan.tests_for_code),
    };
    let others = plan
        .test_groups
        .iter()
        .filter(|group| !group.stages.contains(&stage.name));
    let left_out: Vec<String> = others
        .flat_map(|group| &group.tests)
        .map(|start| format!("test(/^{start}/)"))
        .collect();
    let needed = needed.map(|needed| match left_out.is_empty() {
        true => needed,
        false => format!("(({needed}) - ({}))", left_out.join(" | ")),
    });
    let filters: Vec<String> = needed.into_iter().chain(named_with(asked)).collect();
    (!filters.is_empty()).then(|| filters.join(" | "))
}

/// Write how cargo-nextest runs the tests: each test's time in its junit file, and the tests that share their work
/// among threads in the places the plan gives them, before the rest.
pub(super) fn write_nextest_config(plan: &Plan, top: &Path) -> Result<(), String> {
    let one = |(package, test): &(String, String)| format!("(package({package}) & test(={test}))");
    let tests: Vec<String> = plan.sharing_threads.iter().map(one).collect();
    let filter = tests.join(" | ");
    let config = format!(
        "[profile.default.junit]\npath = \"junit.xml\"\n\n[[profile.default.overrides]]\nfilter = '{filter}'\n\
         threads-required = {}\npriority = 100\n",
        plan.places
    );
    fs::create_dir_all(top.join(SCRATCH)).map_err(problem_at(SCRATCH))?;
    fs::write(top.join(NEXTEST_CONFIG), config).map_err(problem_at(NEXTEST_CONFIG))
}

#[cfg(test)]
mod tests {
    use super::super::testing::plan;
    use super::*;

    #[test]
    fn a_change_runs_the_tests_of_the_nearest_line_of_each_file_and_those_asked_for() {
        let plan = plan();
        let check = plan
            .stages
            .iter()
            .find(|stage| stage.changed_files == ChangedFiles::SinceMain)
            .expect("the plan has the check of a branch");
        for (changed, asked, runs) in [
            (
                "src/low.rs",
                "",
                Some("((test(~notes)) - (test(/^walk::/)))"),
            ),
            (
                "src/high/a.rs",
                "",
                Some("((test(~tour::) | test(~walk)) - (test(/^walk::/)))"),
            ),
            (
                "src/low.rs src/high/a.rs",
                "",
                Some("((test(~notes) | test(~tour::) | test(~walk)) - (test(/^walk::/)))"),
            ),
            ("src/high/text.md", "", None),
            ("", "", None),
            ("Makefile", "", Some("((all()) - (test(/^walk::/)))")),
            (
                "src/low.rs Makefile",
                "",
                Some("((all()) - (test(/^walk::/)))"),
            ),
            (
                "src/low.rs",
                "walk undo",
                Some("((test(~notes)) - (test(/^walk::/))) | test(~undo) | test(~walk)"),
            ),
            (
                "src/high/text.md",
                "walk undo",
                Some("test(~undo) | test(~walk)"),
            ),
        ] {
            let words = |text: &str| -> Vec<String> {
                text.split_whitespace().map(str::to_string).collect()
            };
            let filter = tests_to_run(&plan, check, &words(changed), &words(asked));
            assert_eq!(filter.as_deref(), runs, "{changed}, TESTS={asked}");
        }
    }
}
