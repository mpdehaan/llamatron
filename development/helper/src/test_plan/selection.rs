// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What a stage of the test plan runs for the files changed now: each step with its command as it will run, or why it
//! is left out.

use std::collections::BTreeSet;
use std::path::Path;
use std::process::Command;
use std::{env, fs, thread};

use super::needed_tests::{asked_words, is_under, named_with, needed_by, EVERY_TEST};
use super::plan::{placeholder, ChangedFiles, Plan, PlanStep, Stage};
use super::NEXTEST_CONFIG;
use crate::constants::shell_command::SCRATCH;
use crate::constants::subcommands::TIME_TEST;
use crate::constants::test_plan::{self as keys, DATE, DIFF, RUST_COMPILER};
use crate::constants::worktrees::MAIN_BRANCH;
use crate::program_output::{git, output_of};
use crate::test_times::{problem_at, CORES, STARTED};
use crate::text::{MSG_NO_FILE_CHANGED, MSG_NO_TEST_NEEDED};

/// The variable that says how many tests cargo-nextest runs side by side.
const TEST_THREADS: &str = "NEXTEST_TEST_THREADS";

/// A step, and its command as it runs or why it is left out.
pub(super) struct StepChoice<'plan> {
    pub(super) step: &'plan PlanStep,
    pub(super) command: Result<String, String>,
}

/// What each step of a stage does for the files changed now in a copy of the repository.
pub(super) fn choose<'plan>(
    plan: &'plan Plan,
    stage: &Stage,
    steps: Vec<&'plan PlanStep>,
    top: &Path,
) -> Result<Vec<StepChoice<'plan>>, String> {
    let changed = changed_files(plan, stage, top)?;
    let tests = tests_to_run(plan, stage, &changed, &asked_words());
    let words = [
        (keys::FEATURES, plan.features.clone()),
        (keys::PROFILE, stage.profile.clone()),
        (keys::HELPER, helper_of(stage)),
        (keys::NEXTEST_CONFIG, NEXTEST_CONFIG.to_string()),
        (keys::TIME_EACH_TEST, test_timer(stage, top)?),
        (keys::TESTS, tests.clone().unwrap_or_default()),
    ];
    let command_of = |step: &PlanStep| {
        if let Some(why) = why_left_out(step, &changed, top) {
            return Err(why);
        }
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
    Ok(steps
        .into_iter()
        .map(|step| StepChoice {
            step,
            command: command_of(step),
        })
        .collect())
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

/// Why a step is left out for the files changed; none where it runs.
fn why_left_out(step: &PlanStep, changed: &[String], top: &Path) -> Option<String> {
    let paths = step.only_when_changed.as_ref()?;
    let is_touched = |file: &String| paths.iter().any(|path| is_under(file, path));
    let is_missing = |file: &String| !changed.is_empty() && !top.join(file).exists();
    if changed.iter().any(is_touched) || step.or_when_missing.as_ref().is_some_and(is_missing) {
        return None;
    }
    Some(format!("{MSG_NO_FILE_CHANGED}{}", paths.join(", ")))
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

/// The variables under which every test runs through the helper's time-test, which records how long it took: cargo's
/// name for what starts a target's programs is made of this computer's own target.
fn test_timer(stage: &Stage, top: &Path) -> Result<String, String> {
    let compiler = output_of(Command::new(RUST_COMPILER).arg("-vV"))?;
    let target = compiler
        .lines()
        .find_map(|line| line.strip_prefix("host: "))
        .unwrap_or_default();
    let target = target.to_uppercase().replace(['-', '.'], "_");
    let started = output_of(Command::new(DATE).arg("+%Y-%m-%d %H:%M:%S"))?;
    let every_core = || {
        thread::available_parallelism()
            .map_or(1, usize::from)
            .to_string()
    };
    let cores = env::var(TEST_THREADS).unwrap_or_else(|_| every_core());
    let runner = format!("{}/{} {TIME_TEST}", top.display(), helper_of(stage));
    Ok(format!(
        "'CARGO_TARGET_{target}_RUNNER={runner}' '{STARTED}={started}' {CORES}={cores}"
    ))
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
            ("build.sh", "", Some("((all()) - (test(/^walk::/)))")),
            (
                "src/low.rs build.sh",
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

    fn step(or_when_missing: Option<&str>) -> PlanStep {
        PlanStep {
            only_when_changed: Some(vec!["src/ux".to_string(), "build.sh".to_string()]),
            or_when_missing: or_when_missing.map(str::to_string),
            ..PlanStep::default()
        }
    }

    #[test]
    fn a_step_runs_where_a_file_at_or_under_its_paths_changed_and_else_says_which_paths_did_not() {
        let top = Path::new(env!("CARGO_MANIFEST_DIR"));
        let why = |step: &PlanStep, changed: &str| {
            let changed: Vec<String> = changed.split_whitespace().map(str::to_string).collect();
            why_left_out(step, &changed, top)
        };
        let left_out = Some("no file changed under src/ux, build.sh".to_string());
        assert_eq!(why(&step(None), "README.md src/ux/src/lib.rs"), None);
        assert_eq!(why(&step(None), "build.sh"), None);
        assert_eq!(why(&step(None), "src/uxtra/lib.rs"), left_out);
        assert_eq!(why(&step(Some("no file")), "src/model/src/lib.rs"), None);
        assert_eq!(why(&step(Some("no file")), ""), left_out);
        assert_eq!(
            why(&step(Some("Cargo.toml")), "src/model/src/lib.rs"),
            left_out
        );
        assert_eq!(why(&PlanStep::default(), ""), None);
    }
}
