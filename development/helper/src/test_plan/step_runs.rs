// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The steps of the test plan as they run: each started once the steps it waits for have passed, beside the others that
//! can run, its output, exit code and seconds saved in the run's folder, and judged by what the plan asks of it.

use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::mpsc;
use std::time::{Duration, Instant};
use std::{io, thread};

use super::plan::PlanStep;
use crate::constants::shell_command::SHELL;
use crate::constants::test_plan::{CODE_FILE, SECONDS_FILE, TIMES_FILE};
use crate::test_times::{problem_at, take_times, TIME, TIMES_INTO};
use crate::text::{
    MSG_CHECK_TIMES, MSG_STEP_COMPILED, MSG_STEP_EXIT_CODE, MSG_STEP_FAILED, MSG_STEP_NOT_JUDGED,
    MSG_STEP_NOT_RUN, MSG_STEP_OVER_LIMIT, MSG_STEP_TEST_NOT_PASSED,
};

/// How often a step is asked whether it has ended.
const ASKED_EVERY: Duration = Duration::from_millis(20);
/// What cargo says, first on its line, of a crate it compiles; and what a test program says of a test that passed.
const COMPILING: &str = "Compiling ";
const PASSED: &str = " ... ok";

/// Where a run's steps work and save what they print, and whether they also show it as they go.
pub(super) struct StepRuns<'run> {
    pub(super) works_in: &'run Path,
    pub(super) folder: PathBuf,
    pub(super) shows_output: bool,
}

/// The whole seconds a step took by the clock, and of the processors in the programs it ran.
#[derive(Default)]
struct StepTimes {
    clock: u64,
    processor: u64,
}

/// A step that ended, or that never started: how long it took, what it printed, and why it failed, where it did.
struct Ended {
    name: String,
    group: String,
    times: StepTimes,
    output: String,
    problem: Option<String>,
}

impl StepRuns<'_> {
    /// Run some steps, each with its command, and report them: whether every one passed.
    pub(super) fn run(&self, steps: &[(&PlanStep, String)]) -> Result<bool, String> {
        fs::create_dir_all(&self.folder)
            .map_err(|problem| format!("{}: {problem}", self.folder.display()))?;
        let started = Instant::now();
        let ended = self.run_all(steps);
        let has_passed = ended.iter().all(|step| step.problem.is_none());
        for step in &ended {
            self.report(step, steps, has_passed);
        }
        let mut times: Vec<(u64, &str)> = ended
            .iter()
            .map(|step| (step.times.clock, step.name.as_str()))
            .collect();
        times.sort_by_key(|(seconds, _)| std::cmp::Reverse(*seconds));
        let times: Vec<String> = times
            .iter()
            .map(|(seconds, name)| format!("{name} {seconds} s"))
            .collect();
        println!("{MSG_CHECK_TIMES}{}", times.join(" · "));
        println!("check took {} s", started.elapsed().as_secs());
        Ok(has_passed)
    }

    /// Show a failed step's output, that a step's limit was not judged, or, once all passed, the lines of a step's
    /// output that the plan asks to see.
    fn report(&self, ended: &Ended, steps: &[(&PlanStep, String)], has_passed: bool) {
        if let Some(problem) = &ended.problem {
            println!("{}{MSG_STEP_FAILED}{problem}", ended.name);
            if !self.shows_output {
                print!("{}", ended.output);
            }
        }
        let Some((step, _)) = steps.iter().find(|(step, _)| step.name == ended.name) else {
            return;
        };
        if let Some(said) = not_judged(step, &ended.times) {
            println!("{}: {said}", ended.name);
        }
        let words = &step.shows_lines_with;
        if has_passed && !words.is_empty() {
            let is_shown = |line: &&str| words.iter().any(|word| line.contains(word));
            let lines: Vec<&str> = ended.output.lines().filter(is_shown).collect();
            println!("{}: {}", ended.name, lines.join(" "));
        }
    }

    /// Run each step once every step it waits for has passed and none in turn with it runs; one that waits for a step
    /// that failed is never started.
    fn run_all(&self, steps: &[(&PlanStep, String)]) -> Vec<Ended> {
        let mut waiting: Vec<&(&PlanStep, String)> = steps.iter().collect();
        let mut running: Vec<&PlanStep> = Vec::new();
        let mut done: Vec<Ended> = Vec::new();
        let (sender, ends) = mpsc::channel();
        thread::scope(|scope| loop {
            while let Some(place) = waiting
                .iter()
                .position(|(step, _)| can_start(step, steps, &running, &done))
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
            done.push(ended);
        });
        done.extend(waiting.into_iter().map(|(step, _)| not_run(step)));
        done
    }

    /// Run a step to its end and judge it.
    fn run_step(&self, step: &PlanStep, command: &str) -> Ended {
        let started = Instant::now();
        let file = self.folder.join(&step.name);
        let measured = file.with_extension(TIMES_FILE);
        let code = self.run_command(command, &file, &measured);
        let clock = started.elapsed().as_secs();
        let processor = processor_seconds(&measured);
        let output = fs::read(&file).map(|bytes| String::from_utf8_lossy(&bytes).into_owned());
        let output = output.unwrap_or_else(|problem| problem.to_string());
        let shown_code = code
            .as_ref()
            .map_or_else(ToString::to_string, ToString::to_string);
        for (end, value) in [(CODE_FILE, shown_code), (SECONDS_FILE, clock.to_string())] {
            // The numbers are saved for reading later; the run goes by the ones it has.
            let _ = fs::write(file.with_extension(end), format!("{value}\n"));
        }
        let (processor, unmeasured) = match processor {
            Ok(processor) => (processor, None),
            Err(problem) => (0, Some(problem)),
        };
        let times = StepTimes { clock, processor };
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

    /// Run a command with its output into a file, shown as it is written where the run shows it, and its times into
    /// another; its exit code, and 1 for one that a signal ended.
    fn run_command(&self, command: &str, file: &Path, measured: &Path) -> io::Result<i32> {
        let output = File::create(file)?;
        let mut shown = File::open(file)?;
        let mut run = Command::new(TIME);
        run.args(TIMES_INTO)
            .arg(measured)
            .args([SHELL, "-c", command])
            .current_dir(self.works_in);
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

/// The whole seconds of the processors that a file of measured times ends with; the file is then removed.
fn processor_seconds(measured: &Path) -> Result<u64, String> {
    let (_, processor) = take_times(measured)?;
    let processor =
        Duration::try_from_secs_f64(processor).map_err(problem_at(measured.display()))?;
    Ok(processor.as_secs())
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

fn not_run(step: &PlanStep) -> Ended {
    let problem = Some(format!("{MSG_STEP_NOT_RUN}{}", step.after.join(", ")));
    Ended {
        name: step.name.clone(),
        group: step.group.clone(),
        times: StepTimes::default(),
        output: String::new(),
        problem,
    }
}

/// What the plan asks of a step that its command's exit code does not say: every test it names passed, nothing
/// compiled, and its end within its limit, by the clock or by the work it did.
fn problem_of(step: &PlanStep, output: &str, times: &StepTimes) -> Option<String> {
    let has_passed = |test: &&String| {
        output
            .lines()
            .any(|line| line == format!("test {test}{PASSED}"))
    };
    if let Some(test) = step
        .tests_that_must_pass
        .iter()
        .find(|test| !has_passed(test))
    {
        return Some(format!("{MSG_STEP_TEST_NOT_PASSED}{test}"));
    }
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
        };
        let steps: Vec<(&PlanStep, String)> = steps
            .iter()
            .map(|(step, command)| (step, (*command).to_string()))
            .collect();
        let passed = runs.run(&steps).expect("the steps run");
        (
            passed,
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
    fn a_failed_step_stops_those_that_wait_for_it_and_no_other_and_the_run_fails() {
        let steps = [
            (step("failing-step", &[], Some(TURN)), "exit 3"),
            (
                step("next-step", &[], Some(TURN)),
                "echo next >> written.txt",
            ),
            (
                step("waiting-step", &["failing-step"], None),
                "echo waits >> written.txt",
            ),
        ];
        assert_eq!(
            run("step-runs-failure", &steps),
            (false, "next\n".to_string())
        );
    }

    #[test]
    fn a_step_over_its_limit_by_the_clock_fails_only_where_its_own_work_is_over_it_too() {
        let (at_limit, over) = (1, 2);
        let times = |clock, processor| StepTimes { clock, processor };
        let limited = PlanStep {
            clock_seconds_limit: Some(1),
            ..PlanStep::default()
        };
        let within = times(at_limit, over);
        assert_eq!(problem_of(&limited, "", &within), None);
        assert_eq!(not_judged(&limited, &within), None);
        assert_eq!(
            problem_of(&limited, "", &times(over, over)).as_deref(),
            Some("it took 2 s, over its limit of 1 s")
        );
        let delayed = times(over, at_limit);
        assert_eq!(problem_of(&limited, "", &delayed), None);
        assert_eq!(
            not_judged(&limited, &delayed).as_deref(),
            Some("it took 2 s, over its limit of 1 s: not judged, the computer was busy")
        );
    }

    #[test]
    fn a_step_over_its_limit_that_waited_passes_and_one_that_worked_fails() {
        let limited = || PlanStep {
            clock_seconds_limit: Some(0),
            ..step("limited-step", &[], None)
        };
        let (passed, _) = run("step-runs-waiting", &[(limited(), "sleep 1.1")]);
        assert!(passed, "the step waited");
        let two_processor_seconds = "(ulimit -t 2; while :; do :; done); true";
        let (passed, _) = run("step-runs-working", &[(limited(), two_processor_seconds)]);
        assert!(!passed, "the step worked");
    }

    #[test]
    fn a_step_that_compiles_and_one_whose_test_did_not_pass_fail_saying_so() {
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
        let tour = PlanStep {
            tests_that_must_pass: vec!["tour::a".to_string()],
            ..PlanStep::default()
        };
        assert_eq!(problem_of(&tour, "test tour::a ... ok\n"), None);
        let problem = problem_of(&tour, "test tour::a_second ... ok\n");
        assert_eq!(
            problem.as_deref(),
            Some("it does not say that this test passed: tour::a")
        );
    }
}
