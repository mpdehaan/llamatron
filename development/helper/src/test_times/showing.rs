// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The times recorded on the last days shown: each test over a second of the processor with its least, middle and
//! greatest seconds, and each run of the commit check with the sum of its tests' seconds.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use llamatron_strings::template::fill as filled;
use llamatron_strings::text::fill;

use super::recorded::{CheckRun, MeasuredTime, TestTime, TestTimeError};
use crate::constants::test_times::{RECORD_EXTENSION, TEST_TIMES};
use crate::open_lanes::WorkLanes;
use crate::text::{
    ERR_SHOW_TIMES_ARGUMENTS, MSG_RUN_TIMES, MSG_TEST_TIMES, MSG_TEST_TIMES_COLUMNS,
};
use crate::MISUSED;

/// How many of the days recorded are shown where the arguments say none: the last.
const LAST_DAY: usize = 1;
/// The processor seconds a test is shown above.
const SHOWN_ABOVE: f64 = 1.0;
/// The shortest time that the system's time program measures, which a ratio takes for a shorter one.
const SHORTEST_MEASURED: f64 = 0.01;
const HALVES: usize = 2;

/// Show the times recorded on the last day with a record, or on as many of the last such days as the argument says.
pub(crate) fn show_times(arguments: &[String]) -> ExitCode {
    let days = match arguments {
        [] => Some(LAST_DAY),
        [days] => days.parse().ok().filter(|days| *days > 0),
        _ => None,
    };
    let Some(days) = days else {
        eprintln!("{ERR_SHOW_TIMES_ARGUMENTS}");
        return ExitCode::from(MISUSED);
    };
    let folder = WorkLanes::of_this_build().scratch().join(TEST_TIMES);
    match recorded_times(&folder, days) {
        Ok(times) => {
            for line in test_lines(&times).into_iter().chain(run_lines(&times)) {
                println!("{line}");
            }
            ExitCode::SUCCESS
        }
        Err(problem) => {
            eprintln!("{}", problem.message());
            ExitCode::FAILURE
        }
    }
}

/// The times recorded in a folder on as many of its last days as asked for.
fn recorded_times(folder: &Path, days: usize) -> Result<Vec<TestTime>, TestTimeError> {
    let entries = fs::read_dir(folder).into_iter().flatten().flatten();
    let mut files: Vec<PathBuf> = entries.map(|entry| entry.path()).collect();
    files.retain(|file| {
        file.extension()
            .is_some_and(|extension| extension == RECORD_EXTENSION)
    });
    files.sort();
    if files.is_empty() {
        return Err(TestTimeError::NothingRecorded(folder.to_path_buf()));
    }
    let mut times = Vec::new();
    for file in &files[files.len().saturating_sub(days)..] {
        times.extend(times_in(file)?);
    }
    Ok(times)
}

/// The times a day's file records.
fn times_in(file: &Path) -> Result<Vec<TestTime>, TestTimeError> {
    let lines = fs::read_to_string(file)
        .map_err(|problem| TestTimeError::File(file.to_path_buf(), problem))?;
    let times = lines.lines().enumerate().map(|(place, line)| {
        TestTime::from_line(line).ok_or_else(|| TestTimeError::Line(file.to_path_buf(), place + 1))
    });
    times.collect()
}

/// The least, the middle and the greatest of a test's seconds over its runs.
struct TimeSpread {
    least: f64,
    middle: f64,
    greatest: f64,
}

impl TimeSpread {
    /// The spread of one of a test's two times over its runs; the middle of an even count is midway between two.
    fn new(times: &[MeasuredTime], seconds: fn(&MeasuredTime) -> f64) -> TimeSpread {
        let mut sorted: Vec<f64> = times.iter().map(seconds).collect();
        sorted.sort_by(f64::total_cmp);
        let at = |place: usize| sorted.get(place).copied().unwrap_or_default();
        let last = sorted.len().saturating_sub(1);
        TimeSpread {
            least: at(0),
            middle: f64::midpoint(at(last / HALVES), at(sorted.len() / HALVES)),
            greatest: at(last),
        }
    }

    /// How many times the least the greatest is.
    fn ratio(&self) -> f64 {
        self.greatest / self.least.max(SHORTEST_MEASURED)
    }
}

/// One test's times over its runs, of the processor and by the clock.
struct ShownTest<'a> {
    program: &'a str,
    test: &'a str,
    processor: TimeSpread,
    clock: TimeSpread,
}

impl<'a> ShownTest<'a> {
    fn new((program, test): (&'a str, &'a str), times: &[MeasuredTime]) -> ShownTest<'a> {
        ShownTest {
            program,
            test,
            processor: TimeSpread::new(times, |time| time.processor),
            clock: TimeSpread::new(times, |time| time.clock),
        }
    }

    /// The test's row of the table.
    fn row(&self) -> String {
        let seconds = [&self.processor, &self.clock].map(|spread| {
            [spread.least, spread.middle, spread.greatest, spread.ratio()].map(Into::into)
        });
        let names = [
            (fill::NAME, self.program.into()),
            (fill::TEXT, self.test.into()),
        ];
        filled(MSG_TEST_TIMES, &names, &seconds.concat())
    }
}

/// The table of the tests over a second of the processor, the one that took the most first.
fn test_lines(times: &[TestTime]) -> Vec<String> {
    let mut tests: BTreeMap<(&str, &str), Vec<MeasuredTime>> = BTreeMap::new();
    for time in times {
        let test = (time.program.as_str(), time.test.as_str());
        tests.entry(test).or_default().push(time.time);
    }
    let mut shown: Vec<ShownTest<'_>> = tests
        .into_iter()
        .map(|(test, times)| ShownTest::new(test, &times))
        .filter(|test| test.processor.greatest > SHOWN_ABOVE)
        .collect();
    shown.sort_by(|one, other| other.processor.greatest.total_cmp(&one.processor.greatest));
    let mut lines = vec![MSG_TEST_TIMES_COLUMNS.to_string()];
    lines.extend(shown.iter().map(ShownTest::row));
    lines
}

/// A line for each run, in the order they started: its cores, its tests and the sums of their seconds.
fn run_lines(times: &[TestTime]) -> Vec<String> {
    let mut runs: BTreeMap<&CheckRun, Vec<MeasuredTime>> = BTreeMap::new();
    for time in times {
        runs.entry(&time.run).or_default().push(time.time);
    }
    let line = |(run, times): (&CheckRun, Vec<MeasuredTime>)| {
        let sum = |seconds: fn(&MeasuredTime) -> f64| times.iter().map(seconds).sum::<f64>();
        let words = [
            (fill::START, run.started.as_str().into()),
            (fill::NAME, run.lane.as_str().into()),
            (fill::COUNT, run.cores.into()),
            (fill::TOTAL, times.len().into()),
            (fill::SECONDS, sum(|time| time.processor).into()),
            (fill::CLOCK, sum(|time| time.clock).into()),
        ];
        filled(MSG_RUN_TIMES, &words, &[])
    };
    runs.into_iter().map(line).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_FOLDER: &str = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scratch/test_times_tests/showing"
    );
    /// Three runs on three days, on 8, 5 and 8 cores: a long test in each, and a short one beside it in the last.
    const FIRST_DAY: &str = "2026-12-24 09:00:00\tlane\tplaying\tevery_set\t5.00\t20.00\t8\n";
    const SECOND_DAY: &str = "2026-12-25 09:00:00\tlane2\tplaying\tevery_set\t9.00\t40.00\t5\n";
    const THIRD_DAY: &str = "2026-12-26 09:00:00\tlane\tplaying\tevery_set\t6.00\t24.00\t8
2026-12-26 09:00:00\tlane\tplaying\tone_set\t0.50\t0.40\t8
";
    const DAYS: [(&str, &str); 3] = [
        ("2026-12-24.tsv", FIRST_DAY),
        ("2026-12-25.tsv", SECOND_DAY),
        ("2026-12-26.tsv", THIRD_DAY),
    ];

    /// The long test's row over the three days, a space between its columns.
    const LONG_TEST: &str = "20.00 24.00 40.00 2.0 5.00 6.00 9.00 1.8 playing every_set";
    const LONG_TEST_NAME: &str = "playing every_set";
    /// A test that takes longer than the long one.
    const LONGER: &str = "2026-12-26 09:00:00\tlane\tsynths\tevery_note\t9.00\t60.00\t8";
    const LONGER_NAME: &str = "synths every_note";
    /// The folders of records the tests make: of three days, of a day whose second line is cut short, and of none.
    const THREE_DAYS: &str = "three-days";
    const CUT_SHORT: &str = "cut-short";
    const NO_DAY: &str = "no-day";

    fn times_of(days: &[&str]) -> Vec<TestTime> {
        days.iter()
            .flat_map(|day| day.lines())
            .map(|line| TestTime::from_line(line).expect("a line of a record"))
            .collect()
    }

    /// A folder of records the test makes anew, a file for each day given.
    fn test_records(name: &str, days: &[(&str, &str)]) -> PathBuf {
        let folder = Path::new(TEST_FOLDER).join(name);
        if folder.exists() {
            fs::remove_dir_all(&folder).expect("the last run's folder is removed");
        }
        fs::create_dir_all(&folder).expect("the test's folder is made");
        for (file, lines) in days {
            fs::write(folder.join(file), lines).expect("the day's file is written");
        }
        folder
    }

    #[test]
    fn a_test_over_a_second_is_shown_with_its_least_middle_and_greatest_seconds_and_their_ratios() {
        let lines = test_lines(&times_of(&[FIRST_DAY, SECOND_DAY, THIRD_DAY]));
        let [_, row] = &lines[..] else {
            panic!("one test is over a second: {lines:?}");
        };
        let shown: Vec<&str> = row.split_whitespace().collect();
        assert_eq!(shown.join(" "), LONG_TEST);
    }

    #[test]
    fn the_test_that_took_the_most_is_shown_first() {
        let lines = test_lines(&times_of(&[THIRD_DAY, LONGER]));
        let [_, first, second] = &lines[..] else {
            panic!("two tests are over a second: {lines:?}");
        };
        assert!(first.ends_with(LONGER_NAME) && second.ends_with(LONG_TEST_NAME));
    }

    #[test]
    fn each_run_is_shown_with_its_cores_and_the_sum_of_its_tests_seconds() {
        let expected = [
            "2026-12-25 09:00:00, lane2, 5 cores: tests 1, processor seconds 40.0, clock seconds 9.0",
            "2026-12-26 09:00:00, lane, 8 cores: tests 2, processor seconds 24.4, clock seconds 6.5",
        ];
        assert_eq!(run_lines(&times_of(&[THIRD_DAY, SECOND_DAY])), expected);
    }

    #[test]
    fn the_times_of_as_many_of_the_last_days_as_asked_for_are_read() {
        let folder = test_records(THREE_DAYS, &DAYS);
        let last_two = recorded_times(&folder, LAST_DAY + 1).expect("the records are read");
        assert_eq!(last_two, times_of(&[SECOND_DAY, THIRD_DAY]));
        let every_day = recorded_times(&folder, DAYS.len() + 1).expect("the records are read");
        assert_eq!(every_day, times_of(&[FIRST_DAY, SECOND_DAY, THIRD_DAY]));
    }

    #[test]
    fn a_line_that_cannot_be_read_is_refused_naming_its_file_and_its_number() {
        let cut_short = format!("{FIRST_DAY}2026-12-24 09:00:00\tlane");
        let folder = test_records(CUT_SHORT, &[("2026-12-24.tsv", &cut_short)]);
        let refused = recorded_times(&folder, LAST_DAY).expect_err("the second line is cut short");
        let said = refused.message();
        assert!(said.contains("2026-12-24.tsv, line 2"), "{said}");
    }

    #[test]
    fn a_folder_with_no_record_is_refused_naming_it() {
        let folder = test_records(NO_DAY, &[]);
        let refused = recorded_times(&folder, LAST_DAY).expect_err("nothing is recorded");
        assert!(refused.message().contains(&folder.display().to_string()));
    }
}
