// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The subcommands that run development/test_plan.yml: the check, the tests a person asks for, a landing, the push, or
//! one of its steps by hand; what a stage would run; whether the check passed on the files as they are now, which the
//! commit script asks on main; and the check of the tests the file names.

mod changes;
mod checked_files;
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
use self::disk_use::{say_what_is_left, MadeSize};
pub(crate) use self::lane_state::show_lane;
use self::plan::{Plan, PlanStep};
use self::read_digests::ReadDigests;
use self::run_lock::take_lock;
use self::selection::{
    asked_words, clean_left_folders, helper_of, StageRun, StepChoice, UsedPasses,
};
use self::step_runs::{RunEnd, StepRuns};
use self::test_order::write_test_order;
use crate::constants::shell_text::HOME;
use crate::constants::subcommands::{CHECK_TEST_NAMES, RUN};
use crate::constants::test_plan::{
    self as keys, ASKED_TESTS, ASKED_WORDS, BY_HAND, CHECK, CHECK_LOCK, DIFF, LAND, MAKE, PUSH,
    TEST_THREADS,
};
use crate::constants::worktrees::MAIN_BRANCH;
use crate::program_output::{git, run_shown};
use crate::recorded_passes::{
    has_every_test_passed, record_every_test, record_pass, record_test_passes, recorded_pass,
    write_test_digests,
};
use crate::replaced_builds::delete_replaced_builds;
use crate::shell_command::repository;
use crate::test_times::{exit_code, problem_at, time_now, times_folder, RunTimes};
use crate::text::{
    ERR_CHECKED_FILE_CHANGED, ERR_LAND_NO_PROGRAM, ERR_NO_SUCH_STAGE, MSG_CHECK_WAITS,
    MSG_EVERYTHING_PASSED, MSG_LEFT_OUT, MSG_ONLY_ASKED, MSG_RUNS, MSG_WORD_UNKNOWN,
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
            CHECK => check(top, plan),
            ASKED_TESTS => run_asked_tests(top, plan),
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
        if [CHECK, ASKED_TESTS].contains(&stage.as_str()) {
            let digests = ReadDigests::new(plan, top)?;
            let window = windows_record(plan, stage, top, &digests)?;
            run.passes = Some(UsedPasses { digests, window });
        }
        for StepChoice { step, command, .. } in run.choose(plan.steps_of(stage))? {
            match command {
                Ok(command) => println!("{}{MSG_RUNS}{command}", step.name),
                Err(why) => println!("{}{MSG_LEFT_OUT}{why}", step.name),
            }
        }
        Ok(ExitCode::SUCCESS)
    })
}

/// Say, by the exit code, whether the check passed on the files as they are now.
pub(crate) fn passed(_: &[String]) -> ExitCode {
    with_plan(|top, plan| {
        let everything = ReadDigests::new(plan, top)?.of_everything();
        Ok(ended(recorded_pass(&everything).is_some()))
    })
}

/// Check the tests the plan names, and the words of tests a person asks for, against the list cargo-nextest gives, as
/// JSON, on the standard input.
pub(crate) fn check_test_names(_: &[String]) -> ExitCode {
    with_plan(|_, plan| {
        let list = io::read_to_string(io::stdin()).map_err(problem_at(CHECK_TEST_NAMES))?;
        let list = load(&list).map_err(|problem| problem.0)?;
        let problems = test_names::problems(plan, &list);
        for problem in &problems {
            println!("{PLAN_FILE}: {problem}");
        }
        let words = asked_words();
        let unknown = test_names::unknown_words(&words, &list);
        for word in &unknown {
            println!("{ASKED_WORDS}: {MSG_WORD_UNKNOWN}{word}");
        }
        Ok(ended(problems.is_empty() && unknown.is_empty()))
    })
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

/// The whole check of the files as they are now, unless it has passed on them already, and what it found the window to
/// show that main's does not; whether it passed.
fn check(top: &Path, plan: &Plan) -> Result<bool, String> {
    let _lock = take_lock(top, CHECK_LOCK, MSG_CHECK_WAITS)?;
    let passes = start_with_passes(top, plan, CHECK)?;
    let everything = passes.digests.of_everything();
    if let Some(pass) = recorded_pass(&everything) {
        let time = [(fill::TIME, time_of_pass(&pass)?.into())];
        println!("{}", named(MSG_EVERYTHING_PASSED, &time));
        return Ok(true);
    }
    println!("{}", said_changes(plan, top)?);
    let mut run = StageRun::new(plan, CHECK, top);
    let window = &run.passes.insert(passes).window;
    window.make_folder()?;
    let programs = run.needed_programs();
    println!(
        "{}",
        said_steps(&run.choose(plan.steps_of(CHECK))?, &programs)
    );
    let end = run_steps(&run, plan.steps_of(CHECK))?;
    if let Some(passes) = run.passes.as_ref().filter(|_| end.has_passed()) {
        passes.window.compare_with_main()?;
        if CheckedFiles::from_disk(plan, top)?.stamp == passes.digests.files().stamp {
            record_pass(&everything)?;
        }
    }
    end.report();
    delete_folder_of_passed(&run, &end)?;
    Ok(end.has_passed())
}

/// When a pass was recorded: the hour and minute, after the day where it is not today.
fn time_of_pass(pass: &str) -> Result<String, String> {
    let (to_the_minute, _) = pass.rsplit_once(':').unwrap_or((pass, ""));
    let now = time_now()?;
    let today = now.split(' ').next().unwrap_or_default();
    let time = to_the_minute.strip_prefix(today).unwrap_or(to_the_minute);
    Ok(time.trim().to_string())
}

/// The tests and the walks whose names contain a word a person asks for, which is not the whole check; whether they
/// passed.
fn run_asked_tests(top: &Path, plan: &Plan) -> Result<bool, String> {
    let _lock = take_lock(top, CHECK_LOCK, MSG_CHECK_WAITS)?;
    let mut run = StageRun::new(plan, ASKED_TESTS, top);
    let passes = start_with_passes(top, plan, ASKED_TESTS)?;
    let passes = run.passes.insert(passes);
    passes.window.make_folder()?;
    println!("{MSG_ONLY_ASKED}{}", asked_words().join(" "));
    run_and_report(&run, plan.steps_of(ASKED_TESTS))
}

/// What a run that starts now needs to use the passes recorded, once what the runs before it left is taken in.
fn start_with_passes<'plan>(
    top: &Path,
    plan: &'plan Plan,
    stage: &str,
) -> Result<UsedPasses<'plan>, String> {
    let digests = ReadDigests::new(plan, top)?;
    clean_left_folders(top, &digests)?;
    let window = windows_record(plan, stage, top, &digests)?;
    Ok(UsedPasses { digests, window })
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
        write_test_digests(&run.folder, passes.digests.of_test_programs())?;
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

/// Record the steps that passed, each with the digest of what it read, the tests that did, and the pictures that the
/// walks took; an error where a checked file changed while they ran.
fn record_passes(
    run: &StageRun<'_>,
    passes: &UsedPasses<'_>,
    (choices, end): (&[StepChoice<'_>], &RunEnd),
) -> Result<(), String> {
    if CheckedFiles::from_disk(run.plan, run.top)?.files != passes.digests.files().files {
        return Err(ERR_CHECKED_FILE_CHANGED.to_string());
    }
    let passed = choices
        .iter()
        .filter(|choice| end.is_passed(&choice.step.name));
    for StepChoice { step, digest, .. } in passed {
        if step.is_given(keys::TAKE_PICTURES) {
            passes.window.take_pictures(&run.folder)?;
        }
        if step.is_given(keys::TESTS) && run.stage == CHECK {
            let digests = passes.digests.of_test_programs().values();
            digests
                .filter(|digest| !has_every_test_passed(digest))
                .try_for_each(|digest| record_every_test(digest))?;
        }
        if let Some(digest) = digest {
            record_pass(digest)?;
        }
    }
    record_test_passes(&run.folder, passes.digests.of_test_programs())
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
        let window = windows_record(&plan, CHECK, top, &ReadDigests::new(&plan, top)?)?;
        Ok((plan, window))
    };
    MadeSize::from_disk(WorkLanes::of_this_build().main(), top)?.refuse_too_large()?;
    let landed = landing::land(top, plan, check)?;
    let ((plan, window), main) = (&landed.checked, &landed.main_checkout);
    window.save_as_mains(&git(main, &["rev-parse", "--short", "HEAD"])?)?;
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
