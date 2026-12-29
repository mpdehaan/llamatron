// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The subcommands that run development/test_plan.yml: a stage of it (the check, a landing, the push) or one of its
//! steps by hand; what a stage would run; whether a check passed on the files as they are now, which the commit script
//! asks; and the check of the tests and the code the file names.

mod checked_files;
mod landing;
mod needed_tests;
mod plan;
mod read_digests;
mod selection;
mod step_runs;
mod test_names;
mod workspace_crates;

use std::path::Path;
use std::process::{Command, ExitCode};
use std::{env, fs, io};

use llamatron_checks::command_line::MISUSED;
use llamatron_math::Rational;
use llamatron_model::file::data::loading::load;
use llamatron_synthesis::dsp::threads::{cores_to_use, BUILD_JOBS};

use self::checked_files::CheckedFiles;
use self::needed_tests::{asked_words, has_asked_for_every};
use self::plan::{Plan, PlanStep, Stage};
use self::read_digests::ReadDigests;
use self::selection::{helper_of, write_nextest_config, StageRun, StepChoice};
use self::step_runs::StepRuns;
use crate::constants::shell_command::HOME;
use crate::constants::subcommands::{CHECK_TEST_NAMES, RUN};
use crate::constants::test_plan::{
    ASKED_TESTS, BY_HAND, DIFF, LAND, LINE_COUNTS, MAKE, TEST_THREADS,
};
use crate::constants::worktrees::MAIN_BRANCH;
use crate::program_output::{git, run_shown};
use crate::recorded_passes::{record_pass, record_test_passes, write_test_digests};
use crate::shell_command::repository;
use crate::test_times::{exit_code, problem_at, times_folder, RunTimes};
use crate::text::{
    ERR_CHECKED_FILE_CHANGED, ERR_NO_SUCH_STAGE, MSG_LEFT_OUT, MSG_PLAN_DIFFERS, MSG_RUNS,
    MSG_TESTS_PASSED_BEFORE, MSG_WORD_UNKNOWN,
};

const PLAN_FILE: &str = "development/test_plan.yml";
/// The word that runs a landing's steps alone.
const WITHOUT_LANDING: &str = "--without-landing";
/// The file that says how cargo-nextest runs the tests, and the one that names the last stage that passed with the
/// files it checked.
const NEXTEST_CONFIG: &str = "scratch/nextest.toml";
const PASSED: &str = "scratch/check_passed_stamp";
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
        let run = run_with_passes(plan, stage, top)?;
        for StepChoice { step, command, .. } in run.choose(plan.steps_of(&stage.name))? {
            match command {
                Ok(command) => println!("{}{MSG_RUNS}{command}", step.name),
                Err(why) => say_left_out(step, &why),
            }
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
    let runs_here = |step: &&PlanStep| stage.name != LAND || !step.runs_in_main_checkout;
    let steps = plan.steps_of(&stage.name).into_iter().filter(runs_here);
    let run = run_with_passes(plan, stage, top)?;
    let has_passed = run_steps(&run, steps.collect())?;
    if let Some(digests) = run.digests.filter(|_| has_passed) {
        let stamp = format!("{} {}\n", stage.name, digests.stamp());
        fs::write(top.join(PASSED), stamp).map_err(problem_at(PASSED))?;
    }
    Ok(ended(has_passed))
}

/// A run of a stage that uses the passes recorded, where the stage's own pass lets the files it checked be committed.
fn run_with_passes<'plan>(
    plan: &'plan Plan,
    stage: &'plan Stage,
    top: &'plan Path,
) -> Result<StageRun<'plan>, String> {
    let mut run = StageRun::new(plan, stage, top);
    if stage.lets_commit {
        run.digests = Some(ReadDigests::new(plan, stage, top)?);
    }
    Ok(run)
}

/// Run a step by hand, after those it waits for.
fn run_by_hand(top: &Path, plan: &Plan, steps: Vec<&PlanStep>) -> Result<ExitCode, String> {
    say_plan_difference(top)?;
    let stage = stage_named(plan, BY_HAND)?;
    run_steps(&StageRun::new(plan, stage, top), steps).map(ended)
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
    run_steps(&StageRun::new(plan, stage, main), steps).map(ended)
}

/// Do some steps of a run, saying which are left out and why, how cargo-nextest runs the tests written first; whether
/// every one that ran passed. The output of those run by hand shows as it comes.
fn run_steps<'plan>(run: &StageRun<'plan>, steps: Vec<&'plan PlanStep>) -> Result<bool, String> {
    write_nextest_config(run.plan, run.top)?;
    if let Some(digests) = &run.digests {
        write_test_digests(&run.folder, &digests.of_test_programs()?)?;
    }
    let mut commands = Vec::new();
    let mut read: Vec<(&PlanStep, String)> = Vec::new();
    for choice in run.choose(steps)? {
        match choice.command {
            Ok(command) => commands.push((choice.step, command)),
            Err(why) => say_left_out(choice.step, &why),
        }
        read.extend(choice.digest.map(|digest| (choice.step, digest)));
    }
    let steps = StepRuns {
        works_in: run.top,
        folder: run.folder.clone(),
        shows_output: run.stage.name == BY_HAND,
        times: RunTimes::new(times_folder())?,
    };
    let passed = steps.run(&commands)?;
    read.retain(|(step, _)| passed.contains(&step.name));
    record_passes(run, &read)?;
    Ok(passed.len() == commands.len())
}

/// Record the steps that passed, each with the digest of what it read, and the tests that did, where the run uses the
/// passes recorded; an error where a checked file changed while they ran.
fn record_passes(run: &StageRun<'_>, passed: &[(&PlanStep, String)]) -> Result<(), String> {
    let Some(digests) = &run.digests else {
        return Ok(());
    };
    if CheckedFiles::from_disk(run.plan, run.top)?.stamp != digests.stamp() {
        return Err(ERR_CHECKED_FILE_CHANGED.to_string());
    }
    for (_, digest) in passed {
        record_pass(digest)?;
    }
    let reused = record_test_passes(&run.folder)?;
    if reused > 0 {
        println!("{reused}{MSG_TESTS_PASSED_BEFORE}");
    }
    Ok(())
}

fn say_left_out(step: &PlanStep, why: &str) {
    println!("{}{MSG_LEFT_OUT}{why}", step.name);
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
    Ok(runs_here && stamp == CheckedFiles::from_disk(plan, top)?.stamp)
}

#[cfg(test)]
mod testing {
    use std::path::PathBuf;

    use super::*;
    use crate::constants::shell_command::SCRATCH;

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
  sounds: {command: "{each}", each: [low-notes, high-notes], stages: [land], reads: [src/low]}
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
    use crate::constants::shell_command::SCRATCH;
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
            let files = CheckedFiles::from_disk(&plan, &top).expect("the files are read");
            let pass = format!("{stage} {}\n", files.stamp);
            fs::write(top.join(PASSED), pass).expect("the pass is written");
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
