// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The subcommands that run development/test_plan.yml: the check of what changed, the whole check, a landing, the push,
//! or one of its steps by hand; what a stage would run; and the check of the tests the file names.

mod changes;
mod checked_files;
mod committing;
mod disk_use;
mod landing;
mod lane_state;
mod plan;
mod read_digests;
mod run_lock;
mod selection;
mod step_runs;
mod test_names;
mod test_order;
mod time_limits;
mod workspace_crates;

use std::path::Path;
use std::process::{Command, ExitCode};
use std::{env, fs, io};

use llamatron_checks::command_line::MISUSED;
use llamatron_model::file::data::loading::load;
use llamatron_strings::named;
use llamatron_strings::text::fill;
use llamatron_synthesis::dsp::threads::{cores_to_use, BUILD_JOBS};

use self::changes::{said_changes, said_steps, windows_record};
use self::checked_files::CheckedFiles;
pub(crate) use self::committing::check_commit;
use self::disk_use::{say_what_is_left, MadeSize};
pub(crate) use self::lane_state::show_lane;
use self::plan::{Plan, PlanStep};
use self::read_digests::ReadDigests;
use self::run_lock::take_lock;
use self::selection::{
    clean_left_folders, helper_of, record_results, StageRun, StepChoice, UsedPasses,
};
use self::step_runs::{RunEnd, StepRuns};
use self::test_names::{TestCounts, TestList};
use self::test_order::write_test_order;
use crate::check_runs::CheckRuns;
use crate::constants::shell_text::HOME;
use crate::constants::subcommands::{CHECK_TEST_NAMES, RUN};
use crate::constants::test_plan::{
    BY_HAND, CHECK, CHECK_CHANGES, CHECK_LOCK, DIFF, LAND, MAKE, PUSH, TEST_THREADS,
};
use crate::constants::worktrees::MAIN_BRANCH;
use crate::program_output::{git, run_shown};
use crate::recorded_passes::{list_tests, record_pass, recorded_pass, CheckedTest, RunDigests};
use crate::replaced_builds::delete_replaced_builds;
use crate::shell_command::repository;
use crate::test_results::TestOutcome;
use crate::test_times::{exit_code, problem_at, time_now, times_folder, RunTimes};
use crate::text::{
    ERR_CHECKED_FILE_CHANGED, ERR_LAND_NO_PROGRAM, ERR_NO_SUCH_STAGE, ERR_TESTS_LEFT_OUT,
    MSG_CHECK_WAITS, MSG_EVERYTHING_PASSED, MSG_LEFT_OUT, MSG_RUNS,
};
use crate::work_lanes::WorkLanes;

const PLAN_FILE: &str = "development/test_plan.yml";
/// The file that says in which order cargo-nextest starts the tests.
const NEXTEST_CONFIG: &str = "scratch/run/nextest.toml";
/// Where programs are looked for.
const PATH: &str = "PATH";

/// Run a stage of the test plan, or one of the steps run by hand.
pub(crate) fn run(arguments: &[String]) -> ExitCode {
    let [name] = arguments else {
        return ExitCode::from(MISUSED);
    };
    with_plan(|top, plan| {
        let has_passed = match name.as_str() {
            CHECK_CHANGES | CHECK => check(top, plan, name).map(|failed| failed.is_empty()),
            LAND => land(top, plan),
            PUSH => run_and_report(&StageRun::new(plan, PUSH, top), plan.steps_of(PUSH)),
            step => {
                let steps = plan.step_by_hand(step).ok_or_else(|| no_such_stage(plan))?;
                run_and_report(&StageRun::new(plan, BY_HAND, top), steps)
            }
        };
        has_passed.map(ended)
    })
}

/// Say of each step of a stage which command it would run, or why it is left out, and run none.
pub(crate) fn explain(arguments: &[String]) -> ExitCode {
    let [stage] = arguments else {
        return ExitCode::from(MISUSED);
    };
    with_plan(|top, plan| {
        if !plan.stages.contains(stage) {
            return Err(no_such_stage(plan));
        }
        let mut run = StageRun::new(plan, stage, top);
        let mut stages = vec![stage.as_str()];
        if [CHECK, CHECK_CHANGES].contains(&stage.as_str()) {
            let digests = ReadDigests::new(plan, top)?;
            let window = windows_record(top, &digests)?;
            run.passes = Some(UsedPasses { digests, window });
            stages.insert(0, CHECK_CHANGES);
            stages.dedup();
        }
        let steps = stages.into_iter().flat_map(|stage| plan.steps_of(stage));
        for StepChoice { step, command, .. } in run.choose(steps.collect())? {
            match command {
                Ok(command) => println!("{}{MSG_RUNS}{command}", step.name),
                Err(why) => println!("{}{MSG_LEFT_OUT}{why}", step.name),
            }
        }
        Ok(ExitCode::SUCCESS)
    })
}

/// Read the list of tests that cargo-nextest gives, as JSON, on the standard input: check the tests that the plan names
/// against it, and give it to the run that started this program, saying how many of the tests run now.
pub(crate) fn check_test_names(_: &[String]) -> ExitCode {
    with_plan(|top, plan| {
        let list = io::read_to_string(io::stdin()).map_err(problem_at(CHECK_TEST_NAMES))?;
        let list = TestList::from_data(&load(&list).map_err(|problem| problem.0)?);
        let mut problems = list.problems(plan);
        let tests = list.into_checked();
        problems.extend(plan.time_limits.problems(top, &tests)?);
        for problem in &problems {
            println!("{PLAN_FILE}: {problem}");
        }
        let counts = TestCounts::of(&tests);
        if let Some(to_run) = list_tests(tests)? {
            println!("{}", counts.said(&to_run));
        }
        Ok(ended(problems.is_empty()))
    })
}

/// What to say of a test of the check that took longer than the plan lets it, by its seconds by the clock and of the
/// processors.
pub(crate) fn time_limit_passed(
    test: &CheckedTest,
    times: (f64, f64),
) -> Result<Option<String>, String> {
    let plan = Plan::from_repository(&repository())?;
    Ok(plan.time_limits.passed_by(test, times))
}

/// Do something with the plan of the repository this program was built in.
fn with_plan(work: impl FnOnce(&Path, &Plan) -> Result<ExitCode, String>) -> ExitCode {
    with_plan_of(&repository(), work)
}

/// Do something with the plan of a copy of the repository, by its top folder, Rust's own tools first among the programs
/// it starts, each of which is told how many cores to use; the exit code of what was done.
fn with_plan_of(
    top: &Path,
    work: impl FnOnce(&Path, &Plan) -> Result<ExitCode, String>,
) -> ExitCode {
    let own_path = env::var(PATH).unwrap_or_default();
    let home = env::var(HOME).unwrap_or_default();
    env::set_var(PATH, format!("{home}/.cargo/bin:{own_path}"));
    set_cores_to_use();
    exit_code(Plan::from_repository(top).and_then(|plan| work(top, &plan)))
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
    let mut names: Vec<&str> = plan.stages.iter().map(String::as_str).collect();
    names.retain(|name| *name != BY_HAND);
    names.extend(plan.steps_of(BY_HAND).iter().map(|step| step.name.as_str()));
    format!("{ERR_NO_SUCH_STAGE}{}", names.join(", "))
}

/// Check the files as they are now, unless the stage has passed on them already: the steps of check-changes, and then,
/// for the whole check, those that it alone has, and what the window shows that main's does not. The names of the tests
/// and steps that failed: none where it passed.
fn check(top: &Path, plan: &Plan, stage: &str) -> Result<Vec<String>, String> {
    let _lock = take_lock(top, CHECK_LOCK, MSG_CHECK_WAITS)?;
    let digests = ReadDigests::new(plan, top)?;
    if let Some(pass) = recorded_pass(&digests.of_stage_now(stage)) {
        let time = [(fill::TIME, time_of_pass(&pass)?.into())];
        println!("{}", named(MSG_EVERYTHING_PASSED, &time));
        return Ok(Vec::new());
    }
    clean_left_folders(top, &digests)?;
    println!("{}", said_changes(plan, top, &digests)?);
    let window = windows_record(top, &digests)?;
    window.make_folders()?;
    let runs = CheckRuns::of_this_build();
    runs.add_start(stage)?;
    let mut run = StageRun::new(plan, CHECK_CHANGES, top);
    run.passes = Some(UsedPasses { digests, window });
    let has_passed =
        |failed: &Result<Vec<String>, String>| failed.as_ref().is_ok_and(Vec::is_empty);
    let mut failed = check_stage(&run);
    if has_passed(&failed) && stage == CHECK {
        run.stage = CHECK;
        failed = check_stage(&run);
    }
    runs.add_end(TestOutcome::of_success(has_passed(&failed)))?;
    failed
}

/// Run the steps of one stage of the check, unless they have all passed on the same files, and record the pass; the
/// names of the tests and steps that failed.
fn check_stage(run: &StageRun<'_>) -> Result<Vec<String>, String> {
    let (plan, stage) = (run.plan, run.stage);
    let Some(UsedPasses { digests, window }) = &run.passes else {
        return Err(no_such_stage(plan));
    };
    let digest = digests.of_stage_now(stage);
    if recorded_pass(&digest).is_some() {
        return Ok(Vec::new());
    }
    println!("{}", said_steps(&run.choose(plan.steps_of(stage))?));
    if stage == CHECK_CHANGES {
        window.say_pictures();
    }
    let end = run_steps(run, plan.steps_of(stage))?;
    if end.has_passed() {
        if stage == CHECK {
            window.compare_with_main();
        }
        record_stage_pass(run, digests, &digest)?;
    }
    end.report();
    delete_folder_of_passed(run, &end)?;
    Ok(end.failed_names())
}

/// Record that a stage passed, unless its files have changed since it started; an error where a test of the program
/// has not passed on these files, whatever the steps said.
fn record_stage_pass(
    run: &StageRun<'_>,
    digests: &ReadDigests<'_>,
    digest: &str,
) -> Result<(), String> {
    let left_out = run.needed_programs();
    if !left_out.is_empty() {
        return Err(format!("{ERR_TESTS_LEFT_OUT}{}", left_out.join(", ")));
    }
    let now = CheckedFiles::from_disk(run.plan, run.top)?;
    if digests.of_stage(run.stage, &now) == digest {
        record_pass(digest)?;
        if run.stage == CHECK_CHANGES {
            CheckRuns::of_this_build().add_changes_passed(&now.stamp)?;
        }
    }
    Ok(())
}

/// When a pass was recorded: the hour and minute, after the day where it is not today.
fn time_of_pass(pass: &str) -> Result<String, String> {
    let (to_the_minute, _) = pass.rsplit_once(':').unwrap_or((pass, ""));
    let now = time_now()?;
    let today = now.split(' ').next().unwrap_or_default();
    let time = to_the_minute.strip_prefix(today).unwrap_or(to_the_minute);
    Ok(time.trim().to_string())
}

/// Do some steps of a run and say how it went; whether every one passed.
fn run_and_report<'plan>(
    run: &StageRun<'plan>,
    steps: Vec<&'plan PlanStep>,
) -> Result<bool, String> {
    let end = run_steps(run, steps)?;
    end.report();
    delete_folder_of_passed(run, &end)?;
    Ok(end.has_passed())
}

/// Delete the folder of a run that passed. That of one that failed stays until the next check, for a person to read.
fn delete_folder_of_passed(run: &StageRun<'_>, end: &RunEnd) -> Result<(), String> {
    if end.has_passed() {
        fs::remove_dir_all(&run.folder).map_err(problem_at(run.folder.display()))?;
    }
    Ok(())
}

/// Do some steps of a run, the tests that take the longest first, and record what passed.
fn run_steps<'plan>(run: &StageRun<'plan>, steps: Vec<&'plan PlanStep>) -> Result<RunEnd, String> {
    if let Some(passes) = &run.passes {
        write_test_order(run.top)?;
        RunDigests::write(&run.folder, passes.digests.of_test_programs())?;
    }
    let choices = run.choose(steps)?;
    let commands: Vec<(&PlanStep, String)> = choices
        .iter()
        .filter_map(|choice| Some((choice.step, choice.command.clone().ok()?)))
        .collect();
    let steps = StepRuns {
        works_in: run.top,
        folder: run.folder.clone(),
        shows_output: run.stage == BY_HAND,
        times: RunTimes::new(times_folder())?,
    };
    let end = steps.run(&commands)?;
    if let Some(passes) = &run.passes {
        record_passes(run, passes, (&choices, &end))?;
        if let Some(said) = delete_replaced_builds(run.top, Some(&run.plan.profile))? {
            println!("{said}");
        }
    }
    Ok(end)
}

/// Record how the tests ended and the steps that passed, each with the digest of what it read; an error, and no pass
/// recorded, where a checked file changed while they ran.
fn record_passes(
    run: &StageRun<'_>,
    passes: &UsedPasses<'_>,
    (choices, end): (&[StepChoice<'_>], &RunEnd),
) -> Result<(), String> {
    let now = CheckedFiles::from_disk(run.plan, run.top)?;
    let has_changed = now.files != passes.digests.files().files;
    record_results(&run.folder, &passes.digests, has_changed)?;
    if has_changed {
        return Err(ERR_CHECKED_FILE_CHANGED.to_string());
    }
    let passed = choices
        .iter()
        .filter(|choice| end.is_passed(&choice.step.name));
    passed
        .filter_map(|choice| choice.digest.as_deref())
        .try_for_each(record_pass)
}

/// Land the branch: the check of the branch as it will be on main, by the helper that this code builds, then the
/// program that the merge puts in the main checkout, main moved to the branch, and the branch's record of the window
/// made main's.
fn land(top: &Path, plan: &Plan) -> Result<bool, String> {
    let check = || {
        let difference = git(top, &[DIFF, MAIN_BRANCH, "--", PLAN_FILE])?;
        if !difference.is_empty() {
            println!("{difference}");
        }
        let mut build = Command::new(MAKE);
        build.args(["-f", "Makefile.dev", "build-check-helper"]);
        run_shown(build.current_dir(top))?;
        let plan = Plan::from_repository(top)?;
        run_shown(Command::new(top.join(helper_of(&plan))).args([RUN, CHECK]))?;
        if !run_landing_steps(&plan, top, |step| !step.runs_in_main_checkout)? {
            return Err(ERR_LAND_NO_PROGRAM.to_string());
        }
        let window = windows_record(top, &ReadDigests::new(&plan, top)?)?;
        Ok((plan, window))
    };
    MadeSize::from_disk(WorkLanes::of_this_build().main(), top)?.refuse_too_large()?;
    let landed = landing::land(top, plan, check)?;
    let ((plan, window), main) = (&landed.checked, &landed.main_checkout);
    window.save_as_mains(&git(main, &["rev-parse", "--short", "HEAD"])?)?;
    CheckRuns::of_this_build().delete()?;
    let has_passed = run_landing_steps(plan, main, |step| step.runs_in_main_checkout)?;
    say_what_is_left(main, top)?;
    Ok(has_passed)
}

/// Run in a folder the steps of a landing that belong there; whether they passed.
fn run_landing_steps(
    plan: &Plan,
    folder: &Path,
    runs_there: impl Fn(&PlanStep) -> bool,
) -> Result<bool, String> {
    let mut steps = plan.steps_of(LAND);
    steps.retain(|step| runs_there(step));
    run_and_report(&StageRun::new(plan, LAND, folder), steps)
}

fn ended(has_passed: bool) -> ExitCode {
    if has_passed {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

#[cfg(test)]
mod testing {
    use std::path::PathBuf;

    use super::*;
    use crate::shell_command::testing::tests_folder;

    /// A plan with a step of each kind of name.
    pub(super) const PLAN: &str = r#"
checked_files: [src]
features: none
profile: quick
stages: [check, by_hand]
steps:
  build-page: {command: make page, stages: [check, by_hand]}
  style: {command: "{helper} {each}", each: [check-names --all, check-types], stages: [check], after: [build-page]}
  sounds: {command: "{each}", each: [low-notes, high-notes], stages: [check], reads: [src/low]}
  one-tour: {command: tour, stages: [by_hand], after: [build-page], in_turn: tours}
  by-itself: {command: alone, stages: [by_hand]}
tests_run_by_hand:
  llamatron-tests-sets: {"window::real": it opens the window}
test_time_limits: {tour_clock_seconds: 15, test_processor_seconds: 10}
"#;

    pub(super) fn plan() -> Plan {
        Plan::from_text(PLAN).expect("the plan is read")
    }

    /// A folder of a test's own, made anew.
    pub(super) fn test_folder(name: &str) -> PathBuf {
        let folder = tests_folder().join(name);
        if folder.exists() {
            fs::remove_dir_all(&folder).expect("the last run's folder is removed");
        }
        fs::create_dir_all(&folder).expect("the folder is made");
        folder
    }
}
