// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The record of how long the check's tests take, a line a test in a file a day: written as each test runs, and shown.

use std::collections::BTreeMap;
use std::fmt::Display;
use std::io::Write;
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};
use std::{env, fs, process};

use llamatron_math::Rational;
use llamatron_strings::text::fill;
use llamatron_strings::{named, template};

use crate::constants::worktrees::{MAIN_BRANCH, MOVES_OF_MAIN};
use crate::program_output::git;
use crate::records::file_names;
use crate::text::{
    ERR_NOT_DAYS, ERR_NOT_TEST_TIMES, ERR_NO_MOVE_OF_MAIN, ERR_NO_TEST_TIMES, MSG_COMPARED_TIMES,
    MSG_COMPARED_TIMES_COLUMNS, MSG_RUN_TIMES, MSG_TEST_TIMES, MSG_TEST_TIMES_COLUMNS,
    MSG_TIMED_AFTER, MSG_TIMED_BEFORE,
};
use crate::work_lanes::WorkLanes;
use crate::MISUSED;

/// The folder of the record in the main checkout, and the end of each file's name.
const TEST_TIMES: &str = "scratch/test_times";
const RECORD_END: &str = ".tsv";
/// The variables the check sets: the day and time it started, and how many tests it runs side by side.
pub(crate) const STARTED: &str = "LLAMATRON_CHECK_STARTED";
pub(crate) const CORES: &str = "LLAMATRON_CHECK_CORES";
/// The system's time program, with its options that write into a file a program's seconds by the clock, of the
/// processor in the program, and of the processor in the system for it.
pub(crate) const TIME: &str = "/usr/bin/time";
pub(crate) const TIMES_INTO: [&str; 2] = ["-p", "-o"];
/// The processor seconds a test is shown above; the shortest time measured, which a ratio takes for none; and where a
/// spread's middle and greatest times are.
const SHOWN_ABOVE: f64 = 1.0;
const SHORTEST: f64 = 0.01;
const MIDDLE: usize = 1;
const GREATEST: usize = 2;
/// The last runs of a test that a comparison reads on each side of a change.
const RUNS_COMPARED: usize = 5;

/// One test's times: the run of the check, the test program with the test, and its seconds.
struct TestTime {
    run: String,
    test: String,
    processor: f64,
    clock: f64,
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
    let times = days.and_then(|days| recorded_times(&records(), days));
    exit_code(times.map(|times| {
        println!("{}", shown_times(times).join("\n"));
        ExitCode::SUCCESS
    }))
}

/// Show the processor seconds of each test whose name contains one of the words given, as the check recorded them
/// before the code here left main and since.
pub(crate) fn compare_test_times(words: &[String]) -> ExitCode {
    if words.is_empty() {
        return ExitCode::from(MISUSED);
    }
    let left_main = moment_left_main(Path::new("."));
    let compared = left_main.and_then(|moment| {
        let times = recorded_times(&records(), usize::MAX)?;
        compared_times(times, words, &moment)
    });
    exit_code(compared.map(|lines| {
        println!("{}", lines.join("\n"));
        ExitCode::SUCCESS
    }))
}

/// When main came to the commit that the code in a folder started from, by git's record of where main was.
fn moment_left_main(folder: &Path) -> Result<String, String> {
    let start = git(folder, &["merge-base", "HEAD", MAIN_BRANCH])?;
    let moves = git(folder, &MOVES_OF_MAIN)?;
    let mut moves = moves.lines().filter_map(|line| line.split_once(' '));
    let came = moves.find_map(|(commit, moment)| (commit == start).then_some(moment));
    let moment = came.and_then(|moment| moment.split(['{', '}']).nth(1));
    Ok(moment
        .ok_or_else(|| problem_at(start)(ERR_NO_MOVE_OF_MAIN))?
        .to_string())
}

/// The middle of the seconds of each test's last runs on either side of a moment, a line a test, then a line for each
/// that has runs on one side alone.
fn compared_times(
    mut times: Vec<TestTime>,
    words: &[String],
    moment: &str,
) -> Result<Vec<String>, String> {
    times.retain(|time| words.iter().any(|word| time.test.contains(word)));
    if times.is_empty() {
        return Err(problem_at(words.join(" "))(ERR_NO_TEST_TIMES));
    }
    times.sort_by(|one, other| other.run.cmp(&one.run));
    let mut tests: BTreeMap<String, (Vec<f64>, Vec<f64>)> = BTreeMap::new();
    for time in times {
        let is_before = time.run.as_str() < moment;
        let (before, after) = tests.entry(time.test).or_default();
        let seconds = if is_before { before } else { after };
        if seconds.len() < RUNS_COMPARED {
            seconds.push(time.processor);
        }
    }
    let mut lines = vec![MSG_COMPARED_TIMES_COLUMNS.to_string()];
    let mut one_side = Vec::new();
    for (test, (before, after)) in tests {
        if before.is_empty() || after.is_empty() {
            let side = if after.is_empty() {
                MSG_TIMED_BEFORE
            } else {
                MSG_TIMED_AFTER
            };
            one_side.push(named(side, &[(fill::NAME, test.into())]));
            continue;
        }
        let runs = [&before, &after].map(|seconds| seconds.len() as f64);
        let [before, after] = [before, after].map(|seconds| spread(seconds)[MIDDLE]);
        let change = after.max(SHORTEST) / before.max(SHORTEST);
        let numbers = [&[before, after, change], &runs[..]].concat();
        lines.push(filled(MSG_COMPARED_TIMES, &test, &numbers));
    }
    lines.extend(one_side);
    Ok(lines)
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

fn records() -> PathBuf {
    WorkLanes::of_this_build().main().join(TEST_TIMES)
}

/// Run a test through the system's time program and record its times; its exit code, also where they could not be
/// recorded, which is said.
fn run_test(program: &str, given: &[String]) -> Result<ExitCode, String> {
    let variable = |name: &str| env::var(name).map_err(problem_at(name));
    let (started, cores) = (variable(STARTED)?, variable(CORES)?);
    let folder = records();
    fs::create_dir_all(&folder).map_err(problem_at(folder.display()))?;
    let times = folder.join(process::id().to_string());
    let mut timed = Command::new(TIME);
    timed.args(TIMES_INTO).arg(&times).arg(program).args(given);
    let ended = timed.status().map_err(problem_at(TIME))?;
    let own_lane = WorkLanes::of_this_build().lane_of(Path::new(env!("CARGO_MANIFEST_DIR")));
    let lane = own_lane.as_deref().unwrap_or(MAIN_BRANCH);
    let name = program_name(program);
    let test = given.iter().skip_while(|word| *word != "--exact").nth(1);
    let test = test.map_or("", String::as_str);
    let recorded = take_times(&times).and_then(|(clock, processor)| {
        let times = format!("{clock:.2}\t{processor:.2}\t{cores}");
        append_line(
            &folder,
            &format!("{started}\t{lane}\t{name}\t{test}\t{times}\n"),
        )
    });
    if let Err(problem) = recorded {
        eprintln!("{problem}");
    }
    let code = ended.code().and_then(|code| u8::try_from(code).ok());
    Ok(code.map_or(ExitCode::FAILURE, ExitCode::from))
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

/// Add a line to the file of the day it starts with, in one write, so that the lines of tests that end together stay
/// whole.
fn append_line(folder: &Path, line: &str) -> Result<(), String> {
    let day = line.split(' ').next().unwrap_or_default();
    let file = folder.join(format!("{day}{RECORD_END}"));
    let opened = fs::OpenOptions::new().create(true).append(true).open(&file);
    let written = opened.and_then(|mut lines| lines.write_all(line.as_bytes()));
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
        test: format!("{program} {test}"),
        processor: seconds_in(processor)?,
        clock: seconds_in(clock)?,
    })
}

/// The table of the tests over a second of the processor, the one that took the most first, then a line for each run.
fn shown_times(times: Vec<TestTime>) -> Vec<String> {
    let mut tests: BTreeMap<String, (Vec<f64>, Vec<f64>)> = BTreeMap::new();
    let mut runs = tests.clone();
    for time in times {
        for (names, name) in [(&mut tests, time.test), (&mut runs, time.run)] {
            let (processor, clock) = names.entry(name).or_default();
            processor.push(time.processor);
            clock.push(time.clock);
        }
    }
    let mut rows: Vec<(String, Vec<f64>)> = Vec::new();
    for (test, (processor, clock)) in tests {
        rows.push((test, [spread(processor), spread(clock)].concat()));
    }
    rows.retain(|(_, seconds)| seconds[GREATEST] > SHOWN_ABOVE);
    rows.sort_by(|(_, one), (_, other)| other[GREATEST].total_cmp(&one[GREATEST]));
    let mut lines = vec![MSG_TEST_TIMES_COLUMNS.to_string()];
    for (test, seconds) in rows {
        lines.push(filled(MSG_TEST_TIMES, &test, &seconds));
    }
    for (run, (processor, clock)) in runs {
        let sums = [&processor, &clock].map(|seconds| seconds.iter().sum());
        let numbers = [&[processor.len() as f64], &sums[..]].concat();
        lines.push(filled(MSG_RUN_TIMES, &run, &numbers));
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

#[cfg(test)]
mod tests {
    use super::*;

    /// A line that is no test's times, then three days of one long test, the last with a short and a longer one.
    const RECORD: &str = "2026-12-23 09:00:00\tlane
2026-12-24 09:00:00\tlane\tplaying\tevery_set\t5.00\t20.00\t8
2026-12-25 09:00:00\tlane2\tplaying\tevery_set\t9.00\t40.00\t5
2026-12-26 09:00:00\tlane\tplaying\tevery_set\t6.00\t24.00\t8
2026-12-26 09:00:00\tlane\tplaying\tone_set\t0.50\t0.40\t8
2026-12-26 09:00:00\tlane\tsynths\tevery_note\t7.00\t50.00\t8";
    const SHOWN: &str = "   \
   50.00    50.00     50.00     1.0       7.00     7.00      7.00     1.0   synths every_note
   20.00    24.00     40.00     2.0       5.00     6.00      9.00     1.8   playing every_set
2026-12-24 09:00:00, lane, 8 cores: tests 1, processor seconds 20.0, clock seconds 5.0
2026-12-25 09:00:00, lane2, 5 cores: tests 1, processor seconds 40.0, clock seconds 9.0
2026-12-26 09:00:00, lane, 8 cores: tests 3, processor seconds 74.4, clock seconds 13.5";

    #[test]
    fn the_last_days_show_long_tests_and_runs_and_a_record_that_cannot_be_read_says_where() {
        let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../scratch/test_times_tests");
        let _ = fs::remove_dir_all(&folder);
        let none = recorded_times(&folder, 1).err().unwrap_or_default();
        assert!(none.ends_with("test_times_tests: no test times are recorded"));
        fs::create_dir_all(&folder).expect("the test's folder is made");
        for line in RECORD.lines() {
            append_line(&folder, &format!("{line}\n")).expect("the line is recorded");
        }
        let days = 3;
        let times = recorded_times(&folder, days).expect("the last days are read");
        assert_eq!(shown_times(times)[1..].join("\n"), SHOWN);
        let unread = recorded_times(&folder, days + 1).err().unwrap_or_default();
        assert!(unread.ends_with("23.tsv: not a test's times: 2026-12-23 09:00:00\tlane"));
    }

    #[test]
    fn a_named_tests_seconds_before_a_moment_and_since_are_compared_and_one_with_one_side_is_said()
    {
        let lines = RECORD.lines().skip(1);
        let mut times: Vec<TestTime> = lines.filter_map(read_line).collect();
        let word = "every";
        let words = [word.to_string()];
        let compared = compared_times(std::mem::take(&mut times), &words, "2026-12-26 08:00:00");
        let compared = compared.expect("two tests are recorded");
        let shown = "   30.00    24.00     0.8   2 and 1 runs   playing every_set
only since the change: synths every_note";
        assert_eq!(compared[1..].join("\n"), shown);
        assert!(compared_times(times, &words, "").is_err());
    }

    #[test]
    fn a_test_program_is_named_without_the_digest_that_ends_its_files_name() {
        assert_eq!(
            program_name("target/deps/a-test-1c0f3a5b7d9e2468"),
            "a-test"
        );
    }
}
