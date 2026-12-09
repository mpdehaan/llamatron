// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! llamatron held to the retired program's frozen answers: every example set and test set put through a step, and what
//! llamatron makes compared with what the retired program made of the same file. A set changed or made since the
//! answers were frozen is held to llamatron's own answers, committed under development/comparisons/answers/, which
//! change only through --record-approved-export-change, run in the commit that makes the change asked for
//! (.claude/rules/TESTING.md). A set held to neither fails, as a demo whose answer is a failure always does.

mod constants;
mod frozen;
mod matching;
mod stored;

use std::collections::HashMap;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

use llamatron_strings::characters::NEWLINE;
use llamatron_strings::named;
use llamatron_strings::text::fill;

use self::constants::{MIDI_SUFFIX, SET_SUFFIX, TEST_SETS_KEY};
use self::frozen::{Frozen, FrozenStep};
use self::matching::{difference, is_same};
use self::stored::{Held, Stored};
use crate::constants::commands;
use crate::steps::run_step;
use crate::text::{
    ERR_ANSWERS_NOT_RECORDED, MSG_COMPARE_CHANGED, MSG_COMPARE_COUNT, MSG_COMPARE_COUNT_SKIPPING,
    MSG_COMPARE_DIFFERS, MSG_COMPARE_NOT_HELD, MSG_COMPARE_OLDER, MSG_COMPARE_RECORDED,
    MSG_NO_ANSWER_RECORDED, MSG_STEP_PANICKED,
};
use crate::workspace::EXAMPLES;
use crate::DOES_NOT_APPLY;

/// What an answer that went wrong starts with.
pub(super) const FAILED: &str = "FAILED: ";
/// The folders the test sets are found in and the answers kept in, from the top folder.
const TEST_SETS: &str = "development/py_legacy/frozen_test_data/test_data";
const FROZEN_ANSWERS: &str = "development/py_legacy/frozen_test_data/answers";
const OWN_ANSWERS: &str = "development/comparisons/answers";
/// The options every comparison step takes.
const ONLY_OPTION: &str = "--only";
const RECORD_OPTION: &str = "--record-approved-export-change";
const PRINT_OPTION: &str = "--print";
/// How much of why a set is not held is shown.
const SHOWN: usize = 120;

/// How one comparison is asked for: its step and its options.
struct Request {
    step: &'static str,
    only: Option<String>,
    record: bool,
    printed: Option<PathBuf>,
}

impl Request {
    fn read(step: &'static str, arguments: &[String]) -> Request {
        Request {
            step,
            only: option_value(arguments, ONLY_OPTION),
            record: arguments.iter().any(|argument| argument == RECORD_OPTION),
            printed: option_value(arguments, PRINT_OPTION).map(PathBuf::from),
        }
    }
}

/// The argument given after an option, or none where the option is not given.
fn option_value(arguments: &[String], option: &str) -> Option<String> {
    let index = arguments.iter().position(|argument| argument == option)?;
    arguments.get(index + 1).cloned()
}

/// What llamatron made of a set at a step.
enum Answer {
    Made(String),
    NotApplicable,
}

impl Answer {
    fn is_failure(&self) -> bool {
        matches!(self, Answer::Made(text) if text.starts_with(FAILED))
    }
}

/// One set as a comparison holds it: its place as the answers name it, its bytes, its path and what the frozen answers
/// hold for it.
struct ComparedSet {
    key: String,
    bytes: Vec<u8>,
    path: PathBuf,
    frozen: Frozen,
}

impl ComparedSet {
    fn read(top: &Path, frozen: &FrozenStep, path: PathBuf) -> ComparedSet {
        let key = key_of(top, &path);
        let bytes = std::fs::read(&path).unwrap_or_default();
        let frozen = frozen.answer(&key, &bytes);
        ComparedSet {
            key,
            bytes,
            path,
            frozen,
        }
    }

    /// Whether llamatron's answer is needed for the set: it is, unless the step is not one for the set or the set is
    /// in a layout llamatron no longer reads.
    fn needs_answer(&self) -> bool {
        !matches!(self.frozen, Frozen::NotApplicable | Frozen::Older)
    }
}

/// The repository's top folder, two above this crate's.
fn top() -> PathBuf {
    let crate_folder = Path::new(env!("CARGO_MANIFEST_DIR"));
    crate_folder
        .parent()
        .and_then(Path::parent)
        .map_or_else(|| crate_folder.to_path_buf(), Path::to_path_buf)
}

/// Run one comparison step over every set, printing each that differs and a count, and fail where anything differs or
/// goes unheld.
pub(crate) fn compare(step: &'static str, arguments: &[String]) -> ExitCode {
    let top = top();
    let request = Request::read(step, arguments);
    if let Some(file) = &request.printed {
        return print_answer(step, &top, file);
    }
    let frozen = FrozenStep::of(top.join(FROZEN_ANSWERS), step);
    let sets: Vec<ComparedSet> = sets_for(&top, &request)
        .into_iter()
        .map(|path| ComparedSet::read(&top, &frozen, path))
        .collect();
    let asked: Vec<&Path> = sets
        .iter()
        .filter(|set| set.needs_answer())
        .map(|set| set.path.as_path())
        .collect();
    let answers = answers_of(step, &top, &asked);
    let mut comparison = Comparison::new(request, top);
    for set in &sets {
        comparison.count(set, answers.get(set.path.as_path()));
    }
    comparison.report()
}

/// The sets a step is held on: every example and test set, and for the import every example MIDI file, those whose
/// path holds --only's text alone where it is given, in order.
fn sets_for(top: &Path, request: &Request) -> Vec<PathBuf> {
    let mut found = Vec::new();
    files_under(&top.join(EXAMPLES), SET_SUFFIX, &mut found);
    files_under(&top.join(TEST_SETS), SET_SUFFIX, &mut found);
    if request.step == commands::IMPORT {
        files_under(&top.join(EXAMPLES), MIDI_SUFFIX, &mut found);
    }
    found.retain(|path| {
        request
            .only
            .as_ref()
            .is_none_or(|text| path.to_string_lossy().contains(text.as_str()))
    });
    found.sort_by(|one, other| one.components().cmp(other.components()));
    found
}

/// Every file with a suffix under a folder and the folders in it.
fn files_under(folder: &Path, suffix: &str, found: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(folder) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            files_under(&path, suffix, found);
        } else if path
            .extension()
            .is_some_and(|extension| extension == suffix)
        {
            found.push(path);
        }
    }
}

/// A set's place as the answers name it: examples/... or test_data/...
fn key_of(top: &Path, path: &Path) -> String {
    let test_sets = top.join(TEST_SETS);
    if let Ok(inside) = path.strip_prefix(&test_sets) {
        return format!("{TEST_SETS_KEY}/{}", inside.to_string_lossy());
    }
    relative(top, path)
}

/// llamatron's answer for a step on each set, the sets shared among a thread for each core.
fn answers_of<'set>(step: &str, top: &Path, sets: &[&'set Path]) -> HashMap<&'set Path, Answer> {
    let work = SharedAnswers {
        step,
        top,
        sets,
        next: AtomicUsize::new(0),
        made: Mutex::new(HashMap::new()),
    };
    let threads = std::thread::available_parallelism()
        .map_or(1, usize::from)
        .min(sets.len())
        .max(1);
    std::thread::scope(|scope| {
        for _ in 0..threads {
            scope.spawn(|| work.answer_each());
        }
    });
    work.made.into_inner().unwrap_or_default()
}

/// The answers the threads share out: the step, the sets, the next set not yet taken, and the answers made so far.
struct SharedAnswers<'run, 'set> {
    step: &'run str,
    top: &'run Path,
    sets: &'run [&'set Path],
    next: AtomicUsize,
    made: Mutex<HashMap<&'set Path, Answer>>,
}

impl SharedAnswers<'_, '_> {
    /// One thread's share of the answers: the next set not yet taken, until none is left.
    fn answer_each(&self) {
        while let Some(path) = self.sets.get(self.next.fetch_add(1, Ordering::Relaxed)) {
            let answer = answer_of(self.step, self.top, path);
            if let Ok(mut made) = self.made.lock() {
                made.insert(path, answer);
            }
        }
    }
}

/// What llamatron makes of one set at a step: what it printed, that the step is not one for the set, or what went
/// wrong, every path inside the repository written from its top folder, so that an answer recorded on one computer
/// holds on another.
fn answer_of(step: &str, top: &Path, path: &Path) -> Answer {
    let (mut out, mut err) = (String::new(), String::new());
    let shown_path = path.to_string_lossy().to_string();
    let ran = catch_unwind(AssertUnwindSafe(|| {
        run_step(step, &shown_path, &mut out, &mut err)
    }));
    let code = ran.unwrap_or_else(|_| {
        err = named(
            MSG_STEP_PANICKED,
            &[(fill::PATH, shown_path.as_str().into())],
        );
        1
    });
    if code == DOES_NOT_APPLY {
        return Answer::NotApplicable;
    }
    if code != 0 {
        let top_prefix = format!("{}/", top.to_string_lossy());
        return Answer::Made(format!("{FAILED}{}", err.trim().replace(&top_prefix, "")));
    }
    Answer::Made(out.trim_end_matches(NEWLINE).to_string())
}

/// Print llamatron's answer for a step on one file, failing where the step does not apply to it.
fn print_answer(step: &str, top: &Path, file: &Path) -> ExitCode {
    let path = std::fs::canonicalize(file).unwrap_or_else(|_| file.to_path_buf());
    match answer_of(step, top, &path) {
        Answer::Made(text) => {
            println!("{text}");
            ExitCode::SUCCESS
        }
        Answer::NotApplicable => ExitCode::FAILURE,
    }
}

/// An answer to record as approved: the set's place, its bytes and llamatron's answer for it.
struct Approval {
    key: String,
    bytes: Vec<u8>,
    answer: String,
}

/// One comparison as it runs: what was asked, where, the answers it holds sets to, and the counts it reports.
struct Comparison {
    request: Request,
    top: PathBuf,
    stored: Stored,
    differing: usize,
    skipped: usize,
    changed: usize,
    older: usize,
    total: usize,
    unheld: Vec<(PathBuf, String)>,
    recorded: Vec<Approval>,
}

impl Comparison {
    fn new(request: Request, top: PathBuf) -> Comparison {
        let stored = Stored::at(top.join(OWN_ANSWERS));
        Comparison {
            request,
            top,
            stored,
            differing: 0,
            skipped: 0,
            changed: 0,
            older: 0,
            total: 0,
            unheld: Vec::new(),
            recorded: Vec::new(),
        }
    }

    /// Count one set's answer against what holds it.
    fn count(&mut self, set: &ComparedSet, answer: Option<&Answer>) {
        self.total += 1;
        let held = match &set.frozen {
            Frozen::NotApplicable => {
                self.skipped += 1;
                return;
            }
            Frozen::Older => {
                self.older += 1;
                return;
            }
            Frozen::Answer(text) => Held::Text(text.clone()),
            Frozen::Changed => {
                let Some(held) = self.own_answer(set, answer) else {
                    return;
                };
                held
            }
        };
        let Some(Answer::Made(made)) = answer else {
            return;
        };
        if is_same(self.request.step, &held, made) {
            return;
        }
        if self.request.record {
            self.record(set, made);
            return;
        }
        if self.is_approved(set, made) {
            return;
        }
        self.differing += 1;
        let shown = named(
            MSG_COMPARE_DIFFERS,
            &[
                (fill::PATH, relative(&self.top, &set.path).into()),
                (fill::TEXT, difference(&held, made).into()),
            ],
        );
        println!("{shown}");
    }

    /// Whether llamatron's answer is the one approved for the set: a frozen answer that a change the user asked for
    /// replaced holds the set no longer, and its approved one does.
    fn is_approved(&self, set: &ComparedSet, made: &str) -> bool {
        self.stored
            .approved(&set.key, self.request.step, &set.bytes)
            .is_some_and(|approved| is_same(self.request.step, &approved, made))
    }

    fn record(&mut self, set: &ComparedSet, made: &str) {
        self.recorded.push(Approval {
            key: set.key.clone(),
            bytes: set.bytes.clone(),
            answer: made.to_string(),
        });
    }

    /// What holds a set changed since the freeze: its approved answer, or none where it is recorded now, skipped, or
    /// held to nothing.
    fn own_answer(&mut self, set: &ComparedSet, answer: Option<&Answer>) -> Option<Held> {
        let Some(Answer::Made(made)) = answer else {
            self.skipped += 1;
            return None;
        };
        self.changed += 1;
        let failed = answer.is_some_and(Answer::is_failure);
        let demo_failing = set.path.starts_with(self.top.join(EXAMPLES)) && failed;
        if self.request.record && !demo_failing {
            self.record(set, made);
            return None;
        }
        let approved = self
            .stored
            .approved(&set.key, self.request.step, &set.bytes);
        if approved.is_none() || demo_failing {
            let why = if failed {
                made.clone()
            } else {
                MSG_NO_ANSWER_RECORDED.to_string()
            };
            self.unheld.push((set.path.clone(), why));
            return None;
        }
        approved
    }

    /// Print what the comparison found, record what it was asked to, and say whether it passed.
    fn report(&self) -> ExitCode {
        if self.older > 0 {
            println!(
                "{}",
                named(MSG_COMPARE_OLDER, &[(fill::COUNT, self.older.into())])
            );
        }
        if !self.recorded.is_empty() {
            if let Err(problem) = self.stored.record(self.request.step, &self.recorded) {
                let shown = named(
                    ERR_ANSWERS_NOT_RECORDED,
                    &[(fill::PROBLEM, problem.to_string().into())],
                );
                eprintln!("{shown}");
                return ExitCode::FAILURE;
            }
            println!(
                "{}",
                named(
                    MSG_COMPARE_RECORDED,
                    &[(fill::COUNT, self.recorded.len().into())]
                )
            );
        } else if self.changed > 0 {
            let held = self.changed - self.unheld.len();
            println!(
                "{}",
                named(MSG_COMPARE_CHANGED, &[(fill::COUNT, held.into())])
            );
        }
        for (path, why) in &self.unheld {
            let shown: String = why.chars().take(SHOWN).collect();
            let line = named(
                MSG_COMPARE_NOT_HELD,
                &[
                    (fill::PATH, relative(&self.top, path).into()),
                    (fill::TEXT, shown.into()),
                ],
            );
            println!("{line}");
        }
        println!("{}", self.count_line());
        if self.differing > 0 || !self.unheld.is_empty() {
            return ExitCode::FAILURE;
        }
        ExitCode::SUCCESS
    }

    /// How many of the sets compared differ, and how many the step does not apply to.
    fn count_line(&self) -> String {
        let compared =
            self.total - self.skipped - self.older - self.unheld.len() - self.recorded.len();
        let counts = [
            (fill::COUNT, self.differing.into()),
            (fill::TOTAL, compared.into()),
            (fill::NUMBER, self.skipped.into()),
        ];
        if self.skipped > 0 {
            return named(MSG_COMPARE_COUNT_SKIPPING, &counts);
        }
        named(MSG_COMPARE_COUNT, &counts)
    }
}

/// A path written from the top folder.
fn relative(top: &Path, path: &Path) -> String {
    path.strip_prefix(top)
        .unwrap_or(path)
        .to_string_lossy()
        .to_string()
}
