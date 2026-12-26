// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! One test's recorded times, the run of the commit check they belong to, the line they are written as, and why they
//! could not be recorded or read.

use std::path::{Path, PathBuf};

use llamatron_strings::characters::TAB;
use llamatron_strings::named;
use llamatron_strings::text::fill;

use crate::constants::test_times::{
    AFTER_DAY, BEFORE_DIGEST, CLOCK_TIME, CORES_VARIABLE, PROCESSOR_TIMES, RECORD_EXTENSION,
    STARTED_VARIABLE,
};
use crate::text::{
    ERR_NO_TEST_TIMES, ERR_TEST_TIMES_FILE, ERR_TEST_TIMES_LINE, ERR_TEST_TIMES_UNMEASURED,
    ERR_TEST_TIMES_VARIABLE,
};

/// Why a test's times could not be recorded or read.
#[derive(Debug)]
pub(super) enum TestTimeError {
    Variable(&'static str),
    File(PathBuf, std::io::Error),
    Unmeasured(PathBuf),
    Line(PathBuf, usize),
    NothingRecorded(PathBuf),
}

impl TestTimeError {
    pub(super) fn message(&self) -> String {
        let file = |file: &Path| (fill::FILE, file.display().to_string().into());
        match self {
            TestTimeError::Variable(name) => {
                named(ERR_TEST_TIMES_VARIABLE, &[(fill::NAME, (*name).into())])
            }
            TestTimeError::File(path, problem) => {
                let problem = (fill::PROBLEM, problem.to_string().into());
                named(ERR_TEST_TIMES_FILE, &[file(path), problem])
            }
            TestTimeError::Unmeasured(path) => named(ERR_TEST_TIMES_UNMEASURED, &[file(path)]),
            TestTimeError::Line(path, number) => {
                let number = (fill::NUMBER, (*number).into());
                named(ERR_TEST_TIMES_LINE, &[file(path), number])
            }
            TestTimeError::NothingRecorded(folder) => named(ERR_NO_TEST_TIMES, &[file(folder)]),
        }
    }
}

/// One run of the commit check: when it started, the lane it ran in, and how many tests it ran side by side.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct CheckRun {
    pub(super) started: String,
    pub(super) lane: String,
    pub(super) cores: usize,
}

impl CheckRun {
    /// The run this process belongs to, as the commit check's variables say it, in a lane.
    pub(super) fn from_environment(lane: String) -> Result<CheckRun, TestTimeError> {
        let started = std::env::var(STARTED_VARIABLE)
            .map_err(|_| TestTimeError::Variable(STARTED_VARIABLE))?;
        let cores = std::env::var(CORES_VARIABLE)
            .ok()
            .and_then(|cores| cores.parse().ok())
            .ok_or(TestTimeError::Variable(CORES_VARIABLE))?;
        Ok(CheckRun {
            started,
            lane,
            cores,
        })
    }

    /// The file of the day the run started, inside the folder of the records.
    pub(super) fn file(&self, folder: &Path) -> PathBuf {
        let day = self.started.split(AFTER_DAY).next().unwrap_or_default();
        folder.join(day).with_extension(RECORD_EXTENSION)
    }
}

/// How long a program ran, in seconds: by the clock, and of the processor, its own and the system's for it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct MeasuredTime {
    pub(super) clock: f64,
    pub(super) processor: f64,
}

impl MeasuredTime {
    /// The times read from what the system's time program wrote; None where one of them is missing.
    pub(super) fn from_time_program(written: &str) -> Option<MeasuredTime> {
        let words: Vec<&str> = written.split_whitespace().collect();
        let seconds = |name: &str| -> Option<f64> {
            let place = words.iter().position(|word| *word == name)?;
            words.get(place.checked_sub(1)?)?.parse().ok()
        };
        let processor: Option<Vec<f64>> = PROCESSOR_TIMES.into_iter().map(seconds).collect();
        Some(MeasuredTime {
            clock: seconds(CLOCK_TIME)?,
            processor: processor?.iter().sum(),
        })
    }
}

/// The times of one test in one run.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct TestTime {
    pub(super) run: CheckRun,
    pub(super) program: String,
    pub(super) test: String,
    pub(super) time: MeasuredTime,
}

impl TestTime {
    /// The line the times are recorded as, its fields parted by tabs: when the run started, its lane, the test
    /// program, the test, its seconds by the clock and of the processor, and the run's cores.
    pub(super) fn to_line(&self) -> String {
        let CheckRun {
            started,
            lane,
            cores,
        } = &self.run;
        let MeasuredTime { clock, processor } = self.time;
        let (program, test) = (&self.program, &self.test);
        format!("{started}\t{lane}\t{program}\t{test}\t{clock:.2}\t{processor:.2}\t{cores}\n")
    }

    /// The times a line records; None where it is not such a line.
    pub(super) fn from_line(line: &str) -> Option<TestTime> {
        let fields: Vec<&str> = line.split(TAB).collect();
        let [started, lane, program, test, clock, processor, cores] = fields[..] else {
            return None;
        };
        Some(TestTime {
            run: CheckRun {
                started: started.to_string(),
                lane: lane.to_string(),
                cores: cores.parse().ok()?,
            },
            program: program.to_string(),
            test: test.to_string(),
            time: MeasuredTime {
                clock: clock.parse().ok()?,
                processor: processor.parse().ok()?,
            },
        })
    }
}

/// A test program's name: its file's, without the digest cargo ends it with.
pub(super) fn program_name(program: &Path) -> String {
    let file = program.file_name().unwrap_or_default().to_string_lossy();
    let name = file.rsplit_once(BEFORE_DIGEST).map(|(name, _)| name);
    name.unwrap_or(&file).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What the time program writes of a program that ended by itself: its times, and the start of what follows them.
    const WRITTEN: &str = "        2.51 real        14.20 user         0.35 sys
            41943040  maximum resident set size
                   0  average shared memory size
";

    mod test_names {
        pub(super) const LANE: &str = "lane2";
        pub(super) const PROGRAM: &str = "llamatron_ux";
        pub(super) const SHELL: &str = "sh";
    }
    use test_names::{LANE, PROGRAM, SHELL};

    /// The run and the test those times are recorded for, and the line they are recorded as.
    const STARTED: &str = "2026-12-26 15:25:52";
    const CORES: usize = 8;
    const TEST: &str = "window::tests::a_click_opens_a_menu";
    const LINE: &str = "2026-12-26 15:25:52\tlane2\tllamatron_ux\twindow::tests::a_click_opens_a_menu\t2.51\t14.55\t8\n";
    /// A folder of records, and the file in it of the day the run started.
    const RECORDS: &str = "scratch/test_times";
    const DAY_FILE: &str = "scratch/test_times/2026-12-26.tsv";
    /// Programs by their paths, one that cargo built and one of the system's, each with its name.
    const PROGRAMS: [(&str, &str); 2] = [
        (
            "src/target/commit-check/deps/llamatron_ux-1c0f3a5b7d9e2468",
            PROGRAM,
        ),
        ("/bin/sh", SHELL),
    ];

    fn test_time() -> TestTime {
        let time = MeasuredTime::from_time_program(WRITTEN).expect("every time is written");
        TestTime {
            run: CheckRun {
                started: STARTED.to_string(),
                lane: LANE.to_string(),
                cores: CORES,
            },
            program: PROGRAM.to_string(),
            test: TEST.to_string(),
            time,
        }
    }

    #[test]
    fn a_tests_times_are_one_line_of_its_run_its_name_its_clock_and_processor_seconds_and_the_cores(
    ) {
        assert_eq!(test_time().to_line(), LINE);
    }

    #[test]
    fn a_recorded_line_reads_back_as_the_times_it_was_written_from() {
        let read = TestTime::from_line(LINE.trim_end()).expect("a whole line");
        assert_eq!(read.to_line(), LINE);
    }

    #[test]
    fn measures_with_a_time_missing_are_refused() {
        let cut_short = "        2.51 real        14.20 user";
        for written in ["", cut_short, "real user sys"] {
            assert_eq!(MeasuredTime::from_time_program(written), None, "{written}");
        }
    }

    #[test]
    fn a_line_cut_short_or_with_a_word_for_a_number_is_refused() {
        for line in ["", "2026-12-26 15:25:52\tlane2", "a\tb\tc\td\te\tf\tg"] {
            assert_eq!(TestTime::from_line(line), None, "{line}");
        }
    }

    #[test]
    fn a_runs_times_are_recorded_in_the_file_of_the_day_it_started() {
        let file = test_time().run.file(Path::new(RECORDS));
        assert_eq!(file, Path::new(DAY_FILE));
    }

    #[test]
    fn a_test_program_is_named_without_the_digest_that_ends_its_files_name() {
        for (path, name) in PROGRAMS {
            assert_eq!(program_name(Path::new(path)), name);
        }
    }
}
