// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The steps of the test plan as they run: each started once the steps it waits for have passed, beside the others that
//! can run, its output saved in the run's folder, and judged by what the plan asks of it, until the first one fails.

use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::time::{Duration, Instant};
use std::{io, thread};

use llamatron_strings::named;
use llamatron_strings::text::fill;

use super::plan::PlanStep;
use crate::constants::shell_command::SHELL;
use crate::constants::test_plan::TIMES_FILE;
use crate::program_output::end_started_processes;
use crate::test_times::{problem_at, take_times, RunTimes, TIME, TIMES_INTO};
use crate::text::{
    MSG_RUN_FAILED, MSG_RUN_PASSED, MSG_SLOWEST_STEPS, MSG_STEPS_NOT_FINISHED, MSG_STEP_COMPILED,
    MSG_STEP_EXIT_CODE, MSG_STEP_FAILED, MSG_STEP_NOT_JUDGED, MSG_STEP_OUTPUT, MSG_STEP_OVER_LIMIT,
    MSG_TESTS_AGAIN,
};

/// How often a step is asked whether it has ended.
const ASKED_EVERY: Duration = Duration::from_millis(20);
/// What cargo says, first on its line, of a crate it compiles.
const COMPILING: &str = "Compiling ";
/// What cargo-nextest says before the time and the name of a test that failed or that a signal ended; and what a test
/// program says before and after the name of one that failed.
const NEXTEST_FAILURES: [&str; 3] = ["FAIL [", "SIG", "ABORT ["];
const TEST: &str = "test ";
const TEST_FAILED: &str = " ... FAILED";
/// How many of the slowest steps a run names, and how many of the last lines of a failed step it shows.
const SLOWEST: usize = 3;
const LAST_LINES: usize = 40;

/// Where a run's steps work and save what they print, whether they also show it as they go, and the record of their
/// times.
pub(super) struct StepRuns<'run> {
    pub(super) works_in: &'run Path,
    pub(super) folder: PathBuf,
    pub(super) shows_output: bool,
    pub(super) times: RunTimes,
}

/// The whole seconds a step took by the clock, and of the processors in the programs it ran.
#[derive(Default)]
struct StepTimes {
    clock: u64,
    processor: u64,
}

/// A step that ended by itself: how long it took, what it printed, and why it failed, where it did.
struct Ended {
    name: String,
    group: String,
    times: StepTimes,
    output: String,
    problem: Option<String>,
}

/// How a run went: the steps that ended by themselves, and the names of those that its end stopped or never started.
pub(super) struct RunEnd {
    ended: Vec<Ended>,
    unfinished: Vec<String>,
    clock: Duration,
}

impl RunEnd {
    /// Whether every step passed.
    pub(super) fn has_passed(&self) -> bool {
        self.unfinished.is_empty() && self.ended.iter().all(|step| step.problem.is_none())
    }

    /// Whether a step ran and passed.
    pub(super) fn is_passed(&self, step: &str) -> bool {
        self.ended
            .iter()
            .any(|ended| ended.name == step && ended.problem.is_none())
    }

    /// Say which steps took the longest, which did not finish, and how the run ended after how long.
    pub(super) fn report(&self) {
        let mut slowest: Vec<&Ended> = self.ended.iter().collect();
        slowest.sort_by_key(|step| std::cmp::Reverse(step.times.clock));
        let slowest: Vec<String> = slowest
            .iter()
            .take(SLOWEST)
            .map(|step| format!("{} {} s", step.name, step.times.clock))
            .collect();
        println!("{MSG_SLOWEST_STEPS}{}", slowest.join(" · "));
        if !self.unfinished.is_empty() {
            println!("{MSG_STEPS_NOT_FINISHED}{}", self.unfinished.join(", "));
        }
        let ended = if self.has_passed() {
            MSG_RUN_PASSED
        } else {
            MSG_RUN_FAILED
        };
        let seconds = [(fill::COUNT, self.clock.as_secs().to_string().into())];
        println!("{}", named(ended, &seconds));
    }
}

impl StepRuns<'_> {
    /// Run some steps, each with its command, until all have passed or one fails, which is shown.
    pub(super) fn run(&self, steps: &[(&PlanStep, String)]) -> Result<RunEnd, String> {
        fs::create_dir_all(&self.folder).map_err(problem_at(self.folder.display()))?;
        let started = Instant::now();
        let (ended, unfinished) = self.run_all(steps);
        for step in &ended {
            self.show_problem(step);
        }
        Ok(RunEnd {
            ended,
            unfinished,
            clock: started.elapsed(),
        })
    }

    /// Show why a step failed: the tests that did, or what is wrong with it, the last lines it printed, and the command
    /// that runs those tests again.
    fn show_problem(&self, ended: &Ended) {
        let Some(problem) = &ended.problem else {
            return;
        };
        let tests = failed_tests(&ended.output);
        let what = if tests.is_empty() {
            problem.clone()
        } else {
            tests.join(", ")
        };
        println!("{MSG_STEP_FAILED}{}: {what}", ended.name);
        if !self.shows_output {
            let lines: Vec<&str> = ended.output.lines().collect();
            for line in &lines[lines.len().saturating_sub(LAST_LINES)..] {
                println!("  {line}");
            }
            let file = self.folder.join(&ended.name);
            println!("  {MSG_STEP_OUTPUT}{}", file.display());
        }
        if !tests.is_empty() {
            let words = [(fill::NAME, tests.join(" ").into())];
            println!("  {}", named(MSG_TESTS_AGAIN, &words));
        }
    }

    /// Run each step once every step it waits for has passed and none in turn with it runs. The first one that fails
    /// ends the run: those that still run are stopped, and no other starts.
    fn run_all(&self, steps: &[(&PlanStep, String)]) -> (Vec<Ended>, Vec<String>) {
        let mut waiting: Vec<&(&PlanStep, String)> = steps.iter().collect();
        let mut running: Vec<&PlanStep> = Vec::new();
        let mut done: Vec<Ended> = Vec::new();
        let mut unfinished = Vec::new();
        let mut has_failed = false;
        let (sender, ends) = mpsc::channel();
        thread::scope(|scope| loop {
            while let Some(place) = waiting
                .iter()
                .position(|(step, _)| !has_failed && can_start(step, steps, &running, &done))
            {
                let (step, command) = waiting.remove(place);
                running.push(step);
                let sender = sender.clone();
                scope.spawn(move || sender.send(self.run_step(step, command)));
            }
            if running.is_empty() {
                break;
            }
            let Ok(ended): Result<Ended, _> = ends.recv() else {
                break;
            };
            running.retain(|step| step.name != ended.name);
            if has_failed && ended.problem.is_some() {
                unfinished.push(ended.name);
                continue;
            }
            if ended.problem.is_some() {
                has_failed = true;
                if let Err(problem) = end_started_processes() {
                    eprintln!("{problem}");
                }
            }
            done.push(ended);
        });
        unfinished.extend(waiting.into_iter().map(|(step, _)| step.name.clone()));
        (done, unfinished)
    }

    /// Run a step to its end and judge it.
    fn run_step(&self, step: &PlanStep, command: &str) -> Ended {
        let started = Instant::now();
        let file = self.folder.join(&step.name);
        let measured = file.with_extension(TIMES_FILE);
        let code = self.run_command(command, &file, &measured);
        let clock = started.elapsed().as_secs();
        let processor = self.record_times(&step.name, &measured);
        let output = fs::read(&file).map(|bytes| String::from_utf8_lossy(&bytes).into_owned());
        let output = output.unwrap_or_else(|problem| problem.to_string());
        let (processor, unmeasured) = match processor {
            Ok(processor) => (processor, None),
            Err(problem) => (0, Some(problem)),
        };
        let times = StepTimes { clock, processor };
        if let Some(said) = not_judged(step, &times) {
            println!("{}: {said}", step.name);
        }
        let problem = match code {
            Ok(0) => unmeasured.or_else(|| problem_of(step, &output, &times)),
            Ok(code) => Some(format!("{MSG_STEP_EXIT_CODE}{code}")),
            Err(problem) => Some(problem.to_string()),
        };
        Ended {
            name: step.name.clone(),
            group: step.group.clone(),
            times,
            output,
            problem,
        }
    }

    /// Record the times that a step's file of measured times ends with, and remove the file; the whole seconds of the
    /// processors.
    fn record_times(&self, step: &str, measured: &Path) -> Result<u64, String> {
        let times = take_times(measured)?;
        self.times.add_step(step, times);
        let (_, processor) = times;
        let processor =
            Duration::try_from_secs_f64(processor).map_err(problem_at(measured.display()))?;
        Ok(processor.as_secs())
    }

    /// Run a command with its output into a file, shown as it is written where the run shows it, and its times into
    /// another; its exit code, and 1 for one that a signal ended.
    fn run_command(&self, command: &str, file: &Path, measured: &Path) -> io::Result<i32> {
        let output = File::create(file)?;
        let mut shown = File::open(file)?;
        let mut run = Command::new(TIME);
        run.args(TIMES_INTO)
            .arg(measured)
            .args([SHELL, "-c", command])
            .current_dir(self.works_in)
            .stdin(Stdio::null());
        let mut child = run.stdout(output.try_clone()?).stderr(output).spawn()?;
        loop {
            let ended = child.try_wait()?;
            if self.shows_output {
                io::copy(&mut shown, &mut io::stdout())?;
            }
            if let Some(status) = ended {
                return Ok(status.code().unwrap_or(1));
            }
            thread::sleep(ASKED_EVERY);
        }
    }
}

/// Whether a step may start: every step of the run it waits for has passed, and no step in turn with it runs.
fn can_start(
    step: &PlanStep,
    steps: &[(&PlanStep, String)],
    running: &[&PlanStep],
    done: &[Ended],
) -> bool {
    let has_passed = |name: &String| {
        let passed = |ended: &&Ended| {
            ended.problem.is_none() && (ended.name == *name || ended.group == *name)
        };
        steps
            .iter()
            .filter(|(other, _)| other.is_named(name))
            .count()
            == done.iter().filter(passed).count()
    };
    let is_its_turn =
        step.in_turn.is_none() || running.iter().all(|other| other.in_turn != step.in_turn);
    is_its_turn && step.after.iter().all(has_passed)
}

/// The names of the tests that a step's output says failed, each once.
fn failed_tests(output: &str) -> Vec<&str> {
    let mut failed: Vec<&str> = Vec::new();
    for line in output.lines().map(str::trim) {
        let is_nextests = NEXTEST_FAILURES.iter().any(|start| line.starts_with(start));
        let of_nextest = line.split(' ').next_back().filter(|_| is_nextests);
        let of_program = line
            .strip_prefix(TEST)
            .and_then(|line| line.strip_suffix(TEST_FAILED));
        let test = of_nextest.or(of_program);
        failed.extend(test.filter(|test| !failed.contains(test)));
    }
    failed
}

/// What the plan asks of a step that its command's exit code does not say: nothing compiled, and its end within its
/// limit, by the clock or by the work it did.
fn problem_of(step: &PlanStep, output: &str, times: &StepTimes) -> Option<String> {
    let compiled = output
        .lines()
        .find(|line| line.trim_start().starts_with(COMPILING));
    if let Some(line) = compiled.filter(|_| step.compiles_nothing) {
        return Some(format!("{MSG_STEP_COMPILED}{}", line.trim()));
    }
    let limit = passed_limit(step, times).filter(|limit| times.processor > *limit)?;
    Some(over_limit(times, limit))
}

/// What to say of a step that passed its limit by the clock while its own work did not.
fn not_judged(step: &PlanStep, times: &StepTimes) -> Option<String> {
    let limit = passed_limit(step, times).filter(|limit| times.processor <= *limit)?;
    Some(format!("{}{MSG_STEP_NOT_JUDGED}", over_limit(times, limit)))
}

/// The limit of a step that took longer by the clock.
fn passed_limit(step: &PlanStep, times: &StepTimes) -> Option<u64> {
    let limit = u64::try_from(step.clock_seconds_limit?).ok()?;
    (times.clock > limit).then_some(limit)
}

fn over_limit(times: &StepTimes, limit: u64) -> String {
    format!("it took {} s, {MSG_STEP_OVER_LIMIT}{limit} s", times.clock)
}

#[cfg(test)]
mod tests {
    use super::super::testing::test_folder;
    use super::*;

    /// The file that the tests' steps write into, and the group of those that run in turn.
    const WRITTEN: &str = "written.txt";
    const TURN: &str = "one-at-a-time";

    /// A step by its name, the steps it waits for and the group it runs in turn with.
    fn step(name: &str, after: &[&str], in_turn: Option<&str>) -> PlanStep {
        PlanStep {
            name: name.to_string(),
            group: name.to_string(),
            after: after.iter().map(ToString::to_string).collect(),
            in_turn: in_turn.map(str::to_string),
            ..PlanStep::default()
        }
    }

    /// Run steps with their commands in a folder of the test's own: whether they passed, and what they wrote there.
    fn run(folder: &str, steps: &[(PlanStep, &str)]) -> (bool, String) {
        let folder = test_folder(folder);
        let runs = StepRuns {
            works_in: &folder,
            folder: folder.join("the-steps"),
            shows_output: false,
            times: RunTimes::new(folder.join("the-times")).expect("the times' folder is made"),
        };
        let steps: Vec<(&PlanStep, String)> = steps
            .iter()
            .map(|(step, command)| (step, (*command).to_string()))
            .collect();
        let end = runs.run(&steps).expect("the steps run");
        (
            end.has_passed(),
            fs::read_to_string(folder.join(WRITTEN)).unwrap_or_default(),
        )
    }

    #[test]
    fn a_step_starts_once_those_it_waits_for_passed_and_steps_in_turn_never_run_side_by_side() {
        let steps = [
            (
                step("last-step", &["first-step", TURN], None),
                "echo last >> written.txt",
            ),
            (step("first-step", &[], None), "echo first >> written.txt"),
            (
                step("step-one", &["first-step"], Some(TURN)),
                "echo one >> written.txt; sleep 0.2; echo end one >> written.txt",
            ),
            (
                step("step-two", &["first-step"], Some(TURN)),
                "echo two >> written.txt",
            ),
        ];
        let steps = steps.map(|(step, command)| {
            let group = step.in_turn.clone().unwrap_or(step.group.clone());
            (PlanStep { group, ..step }, command)
        });
        let (passed, written) = run("step-runs-order", &steps);
        assert_eq!(
            (passed, written.as_str()),
            (true, "first\none\nend one\ntwo\nlast\n")
        );
    }

    #[test]
    fn a_failed_step_fails_the_run_and_stops_what_runs_and_what_waits() {
        let steps = [
            (
                step("passing-step", &[], None),
                "echo passes >> written.txt",
            ),
            (
                step("failing-step", &["passing-step"], Some(TURN)),
                "exit 3",
            ),
            (
                step("running-step", &["passing-step"], None),
                "sleep 60; echo ran >> written.txt",
            ),
            (
                step("next-step", &["passing-step"], Some(TURN)),
                "echo next >> written.txt",
            ),
        ];
        assert_eq!(
            run("step-runs-failure", &steps),
            (false, "passes\n".to_string())
        );
    }

    #[test]
    fn a_step_that_compiles_fails_saying_so() {
        let problem_of =
            |step: &PlanStep, output: &str| problem_of(step, output, &StepTimes::default());
        let built = PlanStep {
            compiles_nothing: true,
            ..PlanStep::default()
        };
        let compiled = "   Compiling llamatron-math v0.1.0\n    Finished\n";
        assert_eq!(problem_of(&built, "    Finished\n"), None);
        assert_eq!(problem_of(&PlanStep::default(), compiled), None);
        let problem = problem_of(&built, compiled);
        assert_eq!(
            problem.as_deref(),
            Some("it compiled what the build should have: Compiling llamatron-math v0.1.0")
        );
    }
}
