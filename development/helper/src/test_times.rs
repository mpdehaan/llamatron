// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The record of how long the check's tests and the steps of the work take (a build, a record of the window, a
//! comparison), a line a test or step in a file a day: written as each runs, and shown.

use std::collections::BTreeMap;
use std::fmt::Display;
use std::io::Write;
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};
use std::{env, fs, process};

use llamatron_checks::command_line::MISUSED;
use llamatron_math::Rational;
use llamatron_strings::text::fill;
use llamatron_strings::{named, template};
use llamatron_synthesis::dsp::threads::cores_to_use;

use crate::constants::check_runs::TEST_TIMES;
use crate::constants::test_plan::{DATE, TEST_THREADS, TIMED_STEP, TIMED_TEST};
use crate::program_output::output_of;
use crate::record_names::{PICTURES_VARIABLE, RECORD_VARIABLE};
use crate::recorded_passes::{delete_old_files, RunningTest};
use crate::records::file_names;
use crate::test_plan::time_limit_passed;
use crate::test_results::TestOutcome;
use crate::text::{
    ERR_NOT_DAYS, ERR_NOT_TEST_TIMES, ERR_NO_TEST_TIMES, MSG_RUN_TIMES, MSG_TIMES,
    MSG_TIMES_COLUMNS,
};
use crate::work_lanes::WorkLanes;

/// The end of the name of each file of the record.
const RECORD_END: &str = ".tsv";
/// The variables the check sets: the day and time it started, and how many tests it runs side by side.
pub(crate) const STARTED: &str = "LLAMATRON_CHECK_STARTED";
pub(crate) const CORES: &str = "LLAMATRON_CHECK_CORES";
/// The system's time program, with its options that write into a file a program's seconds by the clock, of the
/// processor in the program, and of the processor in the system for it.
pub(crate) const TIME: &str = "/usr/bin/time";
pub(crate) const TIMES_INTO: [&str; 2] = ["-p", "-o"];
/// The seconds a test or a step is shown above; the shortest time measured, which a ratio takes for none; where a
/// spread's greatest time is; and where a row's greatest time by the clock is, after the spread of its processor
/// seconds.
const SHOWN_ABOVE: f64 = 1.0;
const SHORTEST: f64 = 0.01;
const GREATEST: usize = 2;
const SPREAD: usize = 4;
const GREATEST_BY_THE_CLOCK: usize = SPREAD + GREATEST;
/// The last days whose times say which tests are slow.
const DAYS_READ_FOR_ORDER: usize = 2;

/// One test's or step's times: the run of the check, the test program with the test, and its seconds.
struct TestTime {
    run: String,
    program: String,
    test: String,
    processor: f64,
    clock: f64,
}

/// The times of one run as they are recorded: the folder of the record, and when the run started and how many cores it
/// uses, which each of its lines says.
pub(crate) struct RunTimes {
    folder: PathBuf,
    started: String,
    cores: String,
}

impl RunTimes {
    /// The times of a run that starts now, recorded in a folder, whose old files are deleted.
    pub(crate) fn new(folder: PathBuf) -> Result<RunTimes, String> {
        let cores = env::var(TEST_THREADS).unwrap_or_else(|_| cores_to_use().to_string());
        let started = time_now()?;
        delete_old_files(&folder)?;
        RunTimes::in_folder(folder, started, cores)
    }

    /// The times of the check's run that started this program.
    fn from_variables() -> Result<RunTimes, String> {
        let variable = |name: &str| env::var(name).map_err(problem_at(name));
        RunTimes::in_folder(times_folder(), variable(STARTED)?, variable(CORES)?)
    }

    fn in_folder(folder: PathBuf, started: String, cores: String) -> Result<RunTimes, String> {
        fs::create_dir_all(&folder).map_err(problem_at(folder.display()))?;
        Ok(RunTimes {
            folder,
            started,
            cores,
        })
    }

    /// Record a step's seconds by the clock and of the processor, saying so where they cannot be recorded.
    pub(crate) fn add_step(&self, step: &str, times: (f64, f64)) {
        self.add((TIMED_STEP, step), times);
    }

    fn add(&self, (program, test): (&str, &str), (clock, processor): (f64, f64)) {
        let lane = WorkLanes::lane_of_this_build();
        let RunTimes { started, cores, .. } = self;
        let times = format!("{clock:.2}\t{processor:.2}\t{cores}");
        let line = format!("{started}\t{lane}\t{program}\t{test}\t{times}\n");
        if let Err(problem) = append_line(&self.folder, &line) {
            eprintln!("{problem}");
        }
    }
}

/// The day and time now, as a run's lines write when it started.
pub(crate) fn time_now() -> Result<String, String> {
    output_of(Command::new(DATE).arg("+%Y-%m-%d %H:%M:%S"))
}

/// Record a step's times from the file that the system's time program wrote as the step ran, which is then removed.
pub(crate) fn record_step_time(arguments: &[String]) -> ExitCode {
    let [step, file] = arguments else {
        return ExitCode::from(MISUSED);
    };
    let recorded = take_times(Path::new(file)).and_then(|times| {
        RunTimes::new(times_folder())?.add_step(step, times);
        Ok(ExitCode::SUCCESS)
    });
    exit_code(recorded)
}

/// Run a test program, its output and its exit code its own, and record how long the test it is given took; one asked
/// for the list of its tests runs alone.
pub(crate) fn time_test(arguments: &[String]) -> ExitCode {
    let [program, given @ ..] = arguments else {
        return ExitCode::from(MISUSED);
    };
    if given.iter().any(|word| word == "--list") {
        let problem = Command::new(program).args(given).exec();
        return exit_code(Err(problem_at(program)(problem)));
    }
    exit_code(run_test(program, given))
}

/// Show the times of the last days recorded, as many as the argument says, or of the last one.
pub(crate) fn show_times(arguments: &[String]) -> ExitCode {
    let days = arguments.first();
    let days = days.map_or(Ok(1), |days| {
        Rational::parse_whole(days).map_err(|_| format!("{ERR_NOT_DAYS}{days}"))
    });
    let times = days.and_then(|days| recorded_times(&times_folder(), days));
    exit_code(times.map(|times| {
        println!("{}", shown_times(times).join("\n"));
        ExitCode::SUCCESS
    }))
}

/// The names of the tests that took over a second by the clock the last time each ran on the last days recorded, the
/// slowest first; none where no times are recorded.
pub(crate) fn last_slow_tests() -> Vec<String> {
    let mut times = recorded_times(&times_folder(), DAYS_READ_FOR_ORDER).unwrap_or_default();
    times.retain(|time| time.program != TIMED_STEP);
    times.sort_by(|one, other| one.run.cmp(&other.run));
    let last: BTreeMap<&str, f64> = times
        .iter()
        .filter_map(|time| Some((time.test.split_once(' ')?.1, time.clock)))
        .collect();
    let mut slow: Vec<(&str, f64)> = last.into_iter().collect();
    slow.retain(|(_, clock)| *clock > SHOWN_ABOVE);
    slow.sort_by(|(_, one), (_, other)| other.total_cmp(one));
    slow.into_iter().map(|(test, _)| test.to_string()).collect()
}

/// The exit code of what a subcommand did, or of its failure once the problem is said.
pub(crate) fn exit_code(done: Result<ExitCode, String>) -> ExitCode {
    done.unwrap_or_else(|problem| {
        eprintln!("{problem}");
        ExitCode::FAILURE
    })
}

/// What says a problem after the name of the thing it is about.
pub(crate) fn problem_at<P: Display>(place: impl Display) -> impl FnOnce(P) -> String {
    move |problem| format!("{place}: {problem}")
}

/// The folder of the record.
pub(crate) fn times_folder() -> PathBuf {
    WorkLanes::of_this_build().main().join(TEST_TIMES)
}

/// Run the test that a test program is given, its times and how it ended recorded, or count it as passed where it has
/// passed on what its program reads; its exit code.
fn run_test(program: &str, given: &[String]) -> Result<ExitCode, String> {
    let test = given.iter().skip_while(|word| *word != "--exact").nth(1);
    let test = test.map_or("", String::as_str);
    let running = RunningTest::from_variables(test);
    if running.as_ref().is_some_and(RunningTest::has_passed) {
        return Ok(ExitCode::SUCCESS);
    }
    let descriptions = running.as_ref().map(RunningTest::make_descriptions_folder);
    if let Some(folder) = descriptions.transpose()?.flatten() {
        env::set_var(RECORD_VARIABLE, folder);
    }
    if let Some(folder) = running.as_ref().and_then(RunningTest::pictures) {
        env::set_var(PICTURES_VARIABLE, folder);
    }
    let (mut code, times) = time_one_test(program, test, given)?;
    if let Some(running) = running {
        running.save_descriptions()?;
        if let Some(took) = time_limit_passed(running.test(), times)?.filter(|_| code == 0) {
            eprintln!("{took}");
            code = 1;
        }
        running.add_result(TestOutcome::of_success(code == 0))?;
    }
    Ok(ExitCode::from(code))
}

/// Run a test through the system's time program and record its times; its exit code, 1 for a test that a signal ended,
/// with its seconds by the clock and of the processors.
fn time_one_test(program: &str, test: &str, given: &[String]) -> Result<(u8, (f64, f64)), String> {
    let run = RunTimes::from_variables()?;
    let measured = run.folder.join(process::id().to_string());
    let mut timed = Command::new(TIME);
    timed.args(TIMES_INTO).arg(&measured);
    let ended = timed.arg(program).args(given).status();
    let ended = ended.map_err(problem_at(TIME))?;
    let times = take_times(&measured)?;
    run.add((program_name(program), test), times);
    let code = ended.code().and_then(|code| u8::try_from(code).ok());
    Ok((code.unwrap_or(1), times))
}

/// The clock and processor seconds that end what the time program wrote into a file, which is then removed.
pub(crate) fn take_times(file: &Path) -> Result<(f64, f64), String> {
    let written = fs::read_to_string(file).map_err(problem_at(file.display()))?;
    fs::remove_file(file).map_err(problem_at(file.display()))?;
    let words = written.split_whitespace();
    let numbers: Vec<f64> = words.filter_map(seconds_in).collect();
    match numbers[..] {
        [.., clock, own, system] => Ok((clock, own + system)),
        _ => Err(problem_at(TIME)(written)),
    }
}

/// The seconds a text writes; none where it writes no number.
fn seconds_in(text: &str) -> Option<f64> {
    let seconds = Rational::parse(text).ok()?;
    Some(seconds.to_float())
}

/// A test program's name: its file's, without the digest cargo ends it with.
fn program_name(program: &str) -> &str {
    let file = program.rsplit('/').next().unwrap_or(program);
    file.rsplit_once('-').map_or(file, |(name, _)| name)
}

/// Add a line to the file of the day it starts with.
fn append_line(folder: &Path, line: &str) -> Result<(), String> {
    let day = line.split(' ').next().unwrap_or_default();
    append_text(&folder.join(format!("{day}{RECORD_END}")), line)
}

/// Add lines to the end of a file, in one write, so that the lines of tests that end together stay whole.
pub(crate) fn append_text(file: &Path, lines: &str) -> Result<(), String> {
    let opened = fs::OpenOptions::new().create(true).append(true).open(file);
    let written = opened.and_then(|mut file| file.write_all(lines.as_bytes()));
    written.map_err(problem_at(file.display()))
}

/// The times recorded in a folder on its last days.
fn recorded_times(folder: &Path, days: usize) -> Result<Vec<TestTime>, String> {
    let names = file_names(folder);
    let recorded = names.iter().rev().filter(|name| name.ends_with(RECORD_END));
    let mut times = Vec::new();
    for file in recorded.take(days).map(|name| folder.join(name)) {
        let lines = fs::read_to_string(&file).map_err(problem_at(file.display()))?;
        for line in lines.lines() {
            let unread = || problem_at(file.display())(format!("{ERR_NOT_TEST_TIMES}{line}"));
            times.push(read_line(line).ok_or_else(unread)?);
        }
    }
    if times.is_empty() {
        return Err(problem_at(folder.display())(ERR_NO_TEST_TIMES));
    }
    Ok(times)
}

fn read_line(line: &str) -> Option<TestTime> {
    let fields: Vec<&str> = line.split("\t").collect();
    let [started, lane, program, test, clock, processor, cores] = fields[..] else {
        return None;
    };
    Some(TestTime {
        run: format!("{started}, {lane}, {cores} cores"),
        program: program.to_string(),
        test: format!("{program} {test}"),
        processor: seconds_in(processor)?,
        clock: seconds_in(clock)?,
    })
}

/// The table of the steps over a second by the clock, then that of the tests over a second of the processor, the one
/// that took the most first, then a line for each run of the check with the sum of its tests' times.
fn shown_times(times: Vec<TestTime>) -> Vec<String> {
    let (steps, tests): (Vec<_>, Vec<_>) = times
        .into_iter()
        .partition(|time| time.program == TIMED_STEP);
    let mut lines = table(TIMED_STEP, &steps, GREATEST_BY_THE_CLOCK);
    lines.extend(table(TIMED_TEST, &tests, GREATEST));
    for (run, (processor, clock)) in seconds_by(&tests, |time| &time.run) {
        let sums = [&processor, &clock].map(|seconds| seconds.iter().sum());
        let numbers = [&[processor.len() as f64], &sums[..]].concat();
        lines.push(filled(MSG_RUN_TIMES, run, &numbers));
    }
    lines
}

/// The seconds of the processor and by the clock of all the times that share a name.
fn seconds_by(
    times: &[TestTime],
    name: fn(&TestTime) -> &str,
) -> BTreeMap<&str, (Vec<f64>, Vec<f64>)> {
    let mut names: BTreeMap<&str, (Vec<f64>, Vec<f64>)> = BTreeMap::new();
    for time in times {
        let (processor, clock) = names.entry(name(time)).or_default();
        processor.push(time.processor);
        clock.push(time.clock);
    }
    names
}

/// A row for each test or step whose number at one place of the row is over a second, the greatest there first, under
/// a line that names the columns.
fn table(kind: &str, times: &[TestTime], place: usize) -> Vec<String> {
    let mut rows: Vec<(&str, Vec<f64>)> = Vec::new();
    for (name, (processor, clock)) in seconds_by(times, |time| &time.test) {
        rows.push((name, [spread(processor), spread(clock)].concat()));
    }
    rows.retain(|(_, seconds)| seconds[place] > SHOWN_ABOVE);
    rows.sort_by(|(_, one), (_, other)| other[place].total_cmp(&one[place]));
    let mut lines = vec![named(MSG_TIMES_COLUMNS, &[(fill::KIND, kind.into())])];
    for (name, seconds) in rows {
        lines.push(filled(MSG_TIMES, name, &seconds));
    }
    lines
}

fn filled(template: &str, name: &str, numbers: &[f64]) -> String {
    let numbers: Vec<_> = numbers.iter().map(|number| (*number).into()).collect();
    template::fill(template, &[(fill::NAME, name.into())], &numbers)
}

/// The least, the middle and the greatest of a test's seconds, and how many times the least the greatest is; the
/// middle of an even count is midway between two.
fn spread(mut seconds: Vec<f64>) -> Vec<f64> {
    seconds.sort_by(f64::total_cmp);
    let last = seconds.len() - 1;
    let (least, greatest) = (seconds[0], seconds[last]);
    let middle = f64::midpoint(seconds[last / 2], seconds[seconds.len() / 2]);
    vec![least, middle, greatest, greatest / least.max(SHORTEST)]
}
