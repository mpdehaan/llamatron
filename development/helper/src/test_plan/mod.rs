// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The subcommands that run development/test_plan.yml: a stage of it (the check, a landing, the push) or one of its
//! steps by hand; what a stage would run; whether a check passed on the files as they are now, which the commit script
//! asks; and the check of the tests and the code the file names.

mod landing;
mod needed_tests;
mod plan;
mod selection;
mod step_runs;
mod test_names;

use std::path::Path;
use std::process::{self, Command, ExitCode};
use std::time::SystemTime;
use std::{env, fs, io};

use llamatron_checks::command_line::MISUSED;
use llamatron_math::Rational;
use llamatron_model::file::data::loading::load;
use llamatron_synthesis::dsp::threads::{cores_to_use, BUILD_JOBS};

use self::needed_tests::{asked_words, has_asked_for_every};
use self::plan::{Plan, PlanStep, Stage};
use self::selection::{choose, helper_of, write_nextest_config, StepChoice};
use self::step_runs::StepRuns;
use crate::constants::shell_command::{GIT, HOME, SCRATCH};
use crate::constants::subcommands::{CHECK_TEST_NAMES, RUN};
use crate::constants::test_plan::{
    ASKED_TESTS, BY_HAND, DIFF, LAND, LINE_COUNTS, MAKE, TEST_THREADS,
};
use crate::constants::worktrees::{ADD, MAIN_BRANCH};
use crate::program_output::{git, output_of};
use crate::shell_command::repository;
use crate::test_times::{exit_code, problem_at};
use crate::text::{
    ERR_CHECKED_FILE_CHANGED, ERR_NO_SUCH_STAGE, ERR_PROGRAM_FAILED, MSG_LEFT_OUT,
    MSG_PLAN_DIFFERS, MSG_RUNS, MSG_WORD_UNKNOWN,
};

const PLAN_FILE: &str = "development/test_plan.yml";
/// The word that runs a landing's steps alone.
const WITHOUT_LANDING: &str = "--without-landing";
/// The file that says how cargo-nextest runs the tests, the one that names the last stage that passed with the files
/// it checked, and the start of the name of each run's folder in the scratch folder.
const NEXTEST_CONFIG: &str = "scratch/nextest.toml";
const PASSED: &str = "scratch/check_passed_stamp";
const RUN_FOLDER: &str = "check_steps.";
/// Where programs are looked for.
const PATH: &str = "PATH";

/// Run a stage of the test plan, or one of the steps run by hand.
pub(crate) fn run(arguments: &[String]) -> ExitCode {
    let words: Vec<&str> = arguments.iter().map(String::as_str).collect();
    with_plan(|top, plan| match words[..] {
        [LAND] => land(top, plan),
        [LAND, WITHOUT_LANDING] => run_stage(top, plan, LAND),
        [name] if name != BY_HAND && plan.stage(name).is_some() => run_stage(top, plan, name),
        [name] => match plan.step_by_hand(name) {
            Some(steps) => run_by_hand(top, plan, steps),
            None => Err(no_such_stage(plan)),
        },
        _ => Ok(ExitCode::from(MISUSED)),
    })
}

/// Say of each step of a stage which command it would run, or why it is left out, and run none.
pub(crate) fn explain(arguments: &[String]) -> ExitCode {
    let [name] = arguments else {
        return ExitCode::from(MISUSED);
    };
    with_plan(|top, plan| {
        let stage = stage_here(plan, name, top, &asked_words())?;
        for StepChoice { step, command } in choose(plan, stage, plan.steps_of(&stage.name), top)? {
            let (does, what) = match command {
                Ok(command) => (MSG_RUNS, command),
                Err(why) => (MSG_LEFT_OUT, why),
            };
            println!("{}{does}{what}", step.name);
        }
        Ok(ExitCode::SUCCESS)
    })
}

/// Say, by the exit code, whether a check passed on the checked files as they are now: on main, one of a stage that
/// main itself runs.
pub(crate) fn passed(_: &[String]) -> ExitCode {
    with_plan(|top, plan| has_passed(plan, top).map(ended))
}

/// Check the tests the plan names, and the words of tests a person asks for, against the list cargo-nextest gives, as
/// JSON, on the standard input, and the files and folders the plan names tests for against those there are.
pub(crate) fn check_test_names(_: &[String]) -> ExitCode {
    with_plan(|top, plan| {
        let list = io::read_to_string(io::stdin()).map_err(problem_at(CHECK_TEST_NAMES))?;
        let list = load(&list).map_err(|problem| problem.0)?;
        let problems = test_names::problems(plan, top, &list);
        for problem in &problems {
            println!("{PLAN_FILE}: {problem}");
        }
        let words = asked_words();
        let unknown = test_names::unknown_words(&words, &list);
        for word in &unknown {
            println!("{ASKED_TESTS}: {MSG_WORD_UNKNOWN}{word}");
        }
        Ok(ended(problems.is_empty() && unknown.is_empty()))
    })
}

/// Do something with the plan of the repository this program was built in, by its top folder, Rust's own tools first
/// among the programs it starts, each of which is told how many cores to use; the exit code of what was done.
fn with_plan(work: impl FnOnce(&Path, &Plan) -> Result<ExitCode, String>) -> ExitCode {
    let own_path = env::var(PATH).unwrap_or_default();
    let home = env::var(HOME).unwrap_or_default();
    env::set_var(PATH, format!("{home}/.cargo/bin:{own_path}"));
    set_cores_to_use();
    let top = repository();
    exit_code(Plan::from_repository(&top).and_then(|plan| work(&top, &plan)))
}

/// Set the variables that say how many jobs cargo builds with and how many tests run side by side, each where a person
/// has not set it, for every program that this one starts.
fn set_cores_to_use() {
    for variable in [BUILD_JOBS, TEST_THREADS] {
        if env::var_os(variable).is_none() {
            env::set_var(variable, cores_to_use().to_string());
        }
    }
}

fn no_such_stage(plan: &Plan) -> String {
    let stages = plan.stages.iter().map(|stage| &stage.name);
    let steps = plan.steps_of(BY_HAND).into_iter().map(|step| &step.name);
    let names: Vec<&str> = stages
        .filter(|name| *name != BY_HAND)
        .chain(steps)
        .map(String::as_str)
        .collect();
    format!("{ERR_NO_SUCH_STAGE}{}", names.join(", "))
}

/// The stage of a name, or the one main runs in its place where main is checked out or the words of the tests a person
/// asks for ask for every test.
fn stage_here<'plan>(
    plan: &'plan Plan,
    name: &str,
    top: &Path,
    asked: &[String],
) -> Result<&'plan Stage, String> {
    let stage = stage_named(plan, name)?;
    match &stage.on_main {
        Some(on_main) if has_asked_for_every(asked) || is_on_main(top)? => {
            stage_named(plan, on_main)
        }
        _ => Ok(stage),
    }
}

fn stage_named<'plan>(plan: &'plan Plan, name: &str) -> Result<&'plan Stage, String> {
    plan.stage(name).ok_or_else(|| no_such_stage(plan))
}

fn is_on_main(top: &Path) -> Result<bool, String> {
    Ok(git(top, &["rev-parse", "--abbrev-ref", "HEAD"])? == MAIN_BRANCH)
}

/// Run the steps of a stage where they are; for a landing's stage, those that come before main moves.
fn run_stage(top: &Path, plan: &Plan, name: &str) -> Result<ExitCode, String> {
    say_plan_difference(top)?;
    let stage = stage_here(plan, name, top, &asked_words())?;
    let files_before = files_stamp(plan, top)?;
    let runs_here = |step: &&PlanStep| stage.name != LAND || !step.runs_in_main_checkout;
    let steps = plan.steps_of(&stage.name).into_iter().filter(runs_here);
    let commands = commands(plan, stage, steps.collect(), top)?;
    let has_passed = steps_in(top, stage).run(&commands)?;
    if stage.lets_commit && files_stamp(plan, top)? != files_before {
        return Err(ERR_CHECKED_FILE_CHANGED.to_string());
    }
    if stage.lets_commit && has_passed {
        let stamp = format!("{} {files_before}\n", stage.name);
        fs::write(top.join(PASSED), stamp).map_err(problem_at(PASSED))?;
    }
    Ok(ended(has_passed))
}

/// Run a step by hand, after those it waits for.
fn run_by_hand(top: &Path, plan: &Plan, steps: Vec<&PlanStep>) -> Result<ExitCode, String> {
    say_plan_difference(top)?;
    let stage = stage_named(plan, BY_HAND)?;
    let commands = commands(plan, stage, steps, top)?;
    steps_in(top, stage).run(&commands).map(ended)
}

/// Land the branch: its landing's steps run by the helper as the rebased branch's own code builds it, and the steps of
/// the main checkout once main has moved.
fn land(top: &Path, plan: &Plan) -> Result<ExitCode, String> {
    let check = || {
        let difference = git(top, &[DIFF, MAIN_BRANCH, "--", PLAN_FILE])?;
        if !difference.is_empty() {
            println!("{difference}");
        }
        let mut build = Command::new(MAKE);
        build.args(["-f", "Makefile.dev", "build-check-helper"]);
        run_shown(build.current_dir(top))?;
        let plan = Plan::from_repository(top)?;
        let helper = helper_of(stage_named(&plan, LAND)?);
        run_shown(Command::new(top.join(helper)).args([RUN, LAND, WITHOUT_LANDING]))?;
        Ok(plan)
    };
    let landed = landing::land(top, plan, check)?;
    let (plan, main) = (&landed.checked, &landed.main_checkout);
    let stage = stage_named(plan, LAND)?;
    let mut steps = plan.steps_of(LAND);
    steps.retain(|step| step.runs_in_main_checkout);
    let commands = commands(plan, stage, steps, main)?;
    steps_in(main, stage).run(&commands).map(ended)
}

/// Run a program whose output shows as it comes; an error where it fails.
fn run_shown(command: &mut Command) -> Result<(), String> {
    let program = command.get_program().to_string_lossy().into_owned();
    let status = command.status().map_err(problem_at(&program))?;
    let failed = || format!("{program}{ERR_PROGRAM_FAILED}");
    status.success().then_some(()).ok_or_else(failed)
}

/// The steps that run for the files changed now, each with its command, how cargo-nextest runs the tests written first.
fn commands<'plan>(
    plan: &'plan Plan,
    stage: &Stage,
    steps: Vec<&'plan PlanStep>,
    top: &Path,
) -> Result<Vec<(&'plan PlanStep, String)>, String> {
    write_nextest_config(plan, top)?;
    let mut runs = Vec::new();
    for choice in choose(plan, stage, steps, top)? {
        if let Ok(command) = choice.command {
            runs.push((choice.step, command));
        }
    }
    Ok(runs)
}

/// A stage's steps in a copy of the repository, into a folder of this run's own, so that two runs never read each
/// other's output; the output of those run by hand shows as it comes.
fn steps_in<'run>(top: &'run Path, stage: &Stage) -> StepRuns<'run> {
    let now = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH);
    let seconds = now.unwrap_or_default().as_secs();
    let name = format!("{RUN_FOLDER}{seconds}_{}", process::id());
    StepRuns {
        works_in: top,
        folder: top.join(SCRATCH).join(name),
        shows_output: stage.name == BY_HAND,
    }
}

fn ended(has_passed: bool) -> ExitCode {
    if has_passed {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

/// Say by how many lines the plan differs from main's, where it does.
fn say_plan_difference(top: &Path) -> Result<(), String> {
    let changed = git(top, &[DIFF, "--numstat", MAIN_BRANCH, "--", PLAN_FILE])?;
    let counts = changed.split_whitespace().take(LINE_COUNTS);
    let lines: u32 = counts
        .filter_map(|count| Rational::parse_whole::<u32>(count).ok())
        .sum();
    if lines > 0 {
        println!("{MSG_PLAN_DIFFERS}{lines} lines changed");
    }
    Ok(())
}

/// The hash of the tree that the checked files on disk make, tracked or not, through an index of its own, so that the
/// repository's index does not change.
fn files_stamp(plan: &Plan, top: &Path) -> Result<String, String> {
    let index = top
        .join(SCRATCH)
        .join(format!("stamp_index_{}", process::id()));
    fs::create_dir_all(top.join(SCRATCH)).map_err(problem_at(SCRATCH))?;
    let with_index = |arguments: &[&str], files: &[String]| {
        let mut command = Command::new(GIT);
        command.args(arguments).args(files).current_dir(top);
        output_of(command.env("GIT_INDEX_FILE", &index))
    };
    let add = [ADD, "--all", "--"];
    let stamp =
        with_index(&add, &plan.checked_files).and_then(|_| with_index(&["write-tree"], &[]));
    fs::remove_file(&index).map_err(problem_at(index.display()))?;
    stamp
}

/// Whether the last stage that passed lets the files be committed, was run on them as they are now, and is, on main,
/// one main itself runs.
fn has_passed(plan: &Plan, top: &Path) -> Result<bool, String> {
    let recorded = fs::read_to_string(top.join(PASSED)).unwrap_or_default();
    let Some((name, stamp)) = recorded.trim().split_once(' ') else {
        return Ok(false);
    };
    let stage = plan.stage(name).filter(|stage| stage.lets_commit);
    let Some(stage) = stage else {
        return Ok(false);
    };
    let runs_here = stage.on_main.is_none() || !is_on_main(top)?;
    Ok(runs_here && stamp == files_stamp(plan, top)?)
}

#[cfg(test)]
mod testing {
    use std::path::PathBuf;

    use super::*;

    /// A plan with a stage of each kind and a step of each kind of name.
    pub(super) const PLAN: &str = r#"
checked_files: [src]
features: none
stages:
  branch-check: {profile: quick, changed_files: since_main, on_main: land, lets_commit: true}
  land: {profile: quick, changed_files: every, lets_commit: true}
  release-check: {profile: release, changed_files: every}
  by_hand: {profile: quick, changed_files: every}
steps:
  build-page: {command: make page, stages: [branch-check, land, by_hand]}
  style: {command: "{helper} {each}", each: [check-names --all, check-types], stages: [land], after: [build-page]}
  sounds: {command: "{each}", each: {low-notes: [], high-notes: [src/high]}, stages: [land], only_when_changed: [src/low]}
  one-tour: {command: tour, stages: [by_hand], after: [build-page], tests_that_must_pass: ["tour::arrange"]}
  by-itself: {command: alone, stages: [by_hand]}
test_groups:
  walks: {tests: ["walk::"], stages: [land]}
tests_sharing_threads:
  places: 2
  tests: {llamatron-tests: ["notes::every"]}
tests_run_by_hand:
  llamatron-tests: {"window::real": it opens the window}
tests_for_code:
  src: [notes]
  src/high: ["tour::", walk]
  src/high/text.md: []
"#;

    pub(super) fn plan() -> Plan {
        Plan::from_text(PLAN).expect("the plan is read")
    }

    /// A folder of a test's own in the scratch folder, made anew.
    pub(super) fn test_folder(name: &str) -> PathBuf {
        let folder = repository().join(SCRATCH).join(name);
        if folder.exists() {
            fs::remove_dir_all(&folder).expect("the last run's folder is removed");
        }
        fs::create_dir_all(&folder).expect("the folder is made");
        folder
    }
}

#[cfg(test)]
mod tests {
    use super::testing::plan;
    use super::*;
    use crate::constants::test_plan::EVERY_ASKED;
    use crate::constants::worktrees::BRANCHES;
    use crate::shell_command::testing::{commit_once, run_git, test_repository};
    use crate::workspace::PROGRAM_SOURCE;

    const BRANCH_CHECK: &str = "branch-check";

    /// Put a repository on a branch at the commit it is at, its files as they are.
    fn switch_to(top: &Path, branch: &str) {
        let commit = run_git(top, &["rev-parse", "HEAD"]);
        let branch = format!("{BRANCHES}{branch}");
        run_git(top, &["update-ref", &branch, &commit]);
        run_git(top, &["symbolic-ref", "HEAD", &branch]);
    }

    #[test]
    fn a_pass_lets_the_files_it_checked_be_committed_and_on_main_only_one_of_the_stage_main_runs() {
        let top = test_repository("test-plan-passed");
        commit_once(&top);
        switch_to(&top, "a-lane");
        fs::create_dir(top.join(PROGRAM_SOURCE)).expect("the folder is made");
        let file = top.join("src/lib.rs");
        fs::write(&file, "one text").expect("the file is written");
        fs::create_dir(top.join(SCRATCH)).expect("the folder is made");
        let plan = plan();
        let pass = |stage: &str| {
            let stamp = files_stamp(&plan, &top).expect("the files have a stamp");
            fs::write(top.join(PASSED), format!("{stage} {stamp}\n")).expect("the pass is written");
        };
        let is_passed = || has_passed(&plan, &top).expect("the repository is read");
        assert!(!is_passed());
        pass(BRANCH_CHECK);
        assert!(is_passed());
        fs::write(&file, "another text").expect("the file is written");
        assert!(!is_passed());
        pass("release-check");
        assert!(!is_passed());
        pass(BRANCH_CHECK);
        switch_to(&top, MAIN_BRANCH);
        assert!(!is_passed());
        pass(LAND);
        assert!(is_passed());
    }

    #[test]
    fn main_and_a_check_asked_for_every_test_run_the_stage_that_takes_the_place_of_a_branchs_check()
    {
        let top = test_repository("test-plan-on-main");
        commit_once(&top);
        let plan = plan();
        let name = |stage: &str, asked: &str| {
            let asked: Vec<String> = asked.split(' ').map(str::to_string).collect();
            let stage = stage_here(&plan, stage, &top, &asked)?;
            Ok::<_, String>(stage.name.as_str())
        };
        assert_eq!(name(BRANCH_CHECK, "gauge undo"), Ok(LAND));
        switch_to(&top, "a-lane");
        assert_eq!(name(BRANCH_CHECK, "gauge undo"), Ok(BRANCH_CHECK));
        assert_eq!(name(BRANCH_CHECK, EVERY_ASKED), Ok(LAND));
        let unknown = name("no-stage", EVERY_ASKED).err().unwrap_or_default();
        assert!(
            unknown.ends_with("branch-check, land, release-check, build-page, one-tour, by-itself"),
            "{unknown}"
        );
    }
}
