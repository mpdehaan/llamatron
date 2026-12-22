// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! llamatron held to its own approved answers: every example set put through a step, and what llamatron makes compared
//! with the answer committed for the same file under development/comparisons/answers/, which changes only through
//! --record-approved-export-change, run in the commit that makes the change asked for (CLAUDE.md). A set with no
//! answer recorded fails, as a demo whose answer is a failure always does, and so do a set whose recorded answer
//! the step no longer makes and a comparison that compares nothing.

mod constants;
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

use self::constants::{MIDI_SUFFIX, SET_SUFFIX};
use self::matching::{difference, is_same};
use self::stored::{ApprovedAnswers, StoredAnswer};
use crate::constants::commands;
use crate::steps::run_step;
use crate::text::{
    ERR_ANSWERS_NOT_RECORDED, MSG_COMPARE_COUNT, MSG_COMPARE_COUNT_SKIPPING, MSG_COMPARE_DIFFERS,
    MSG_COMPARE_NOTHING, MSG_COMPARE_NOT_HELD, MSG_COMPARE_RECORDED, MSG_NO_ANSWER_MADE,
    MSG_NO_ANSWER_RECORDED, MSG_STEP_NO_LONGER_APPLIES, MSG_STEP_PANICKED,
};
use crate::workspace::EXAMPLES;
use crate::DOES_NOT_APPLY;

/// What an answer that went wrong starts with.
pub(super) const FAILED: &str = "FAILED: ";
/// The folder the answers are kept in, from the top folder.
const OWN_ANSWERS: &str = "development/comparisons/answers";
/// The options every comparison step takes.
const ONLY_OPTION: &str = "--only";
const RECORD_OPTION: &str = "--record-approved-export-change";
const PRINT_OPTION: &str = "--print";
/// The suffixes of every kind of example.
const EXAMPLE_SUFFIXES: [&str; 2] = [SET_SUFFIX, MIDI_SUFFIX];
/// How much of why a set is not held is shown.
const SHOWN: usize = 120;

/// How one comparison is asked for: its step and its options.
struct ComparisonRequest {
    step: &'static str,
    only: Option<String>,
    record: bool,
    printed: Option<PathBuf>,
}

impl ComparisonRequest {
    fn read(step: &'static str, arguments: &[String]) -> ComparisonRequest {
        ComparisonRequest {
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
enum ComparisonAnswer {
    Made(String),
    NotApplicable,
}

/// One set as a comparison holds it: its place as the answers name it, its bytes and its path.
struct ComparedSet {
    key: String,
    bytes: Vec<u8>,
    path: PathBuf,
}

impl ComparedSet {
    fn read(top: &Path, path: PathBuf) -> ComparedSet {
        let key = relative(top, &path);
        let bytes = std::fs::read(&path).unwrap_or_default();
        ComparedSet { key, bytes, path }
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
    let request = ComparisonRequest::read(step, arguments);
    if let Some(file) = &request.printed {
        return print_answer(step, &top, file);
    }
    let sets: Vec<ComparedSet> = examples_named(&top, &request, step_suffixes(step))
        .into_iter()
        .map(|path| ComparedSet::read(&top, path))
        .collect();
    let asked: Vec<&Path> = sets.iter().map(|set| set.path.as_path()).collect();
    let answers = answers_of(step, &top, &asked);
    let mut comparison = Comparison::new(request, top);
    for set in &sets {
        comparison.count(set, answers.get(set.path.as_path()));
    }
    comparison.report()
}

/// The suffixes of the examples a step is held on: every set's, and for the import every MIDI file's.
fn step_suffixes(step: &str) -> &'static [&'static str] {
    if step == commands::IMPORT {
        &EXAMPLE_SUFFIXES
    } else {
        &[SET_SUFFIX]
    }
}

/// The examples with the suffixes given, those whose path holds --only's text alone where it is given, in order.
fn examples_named(top: &Path, request: &ComparisonRequest, suffixes: &[&str]) -> Vec<PathBuf> {
    let mut found = Vec::new();
    for suffix in suffixes {
        files_under(&top.join(EXAMPLES), suffix, &mut found);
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

/// llamatron's answer for a step on each set, the sets shared among a thread for each core.
fn answers_of<'set>(
    step: &str,
    top: &Path,
    sets: &[&'set Path],
) -> HashMap<&'set Path, ComparisonAnswer> {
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
    made: Mutex<HashMap<&'set Path, ComparisonAnswer>>,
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
fn answer_of(step: &str, top: &Path, path: &Path) -> ComparisonAnswer {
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
        return ComparisonAnswer::NotApplicable;
    }
    if code != 0 {
        let top_prefix = format!("{}/", top.to_string_lossy());
        return ComparisonAnswer::Made(format!("{FAILED}{}", err.trim().replace(&top_prefix, "")));
    }
    ComparisonAnswer::Made(out.trim_end_matches(NEWLINE).to_string())
}

/// Print llamatron's answer for a step on one file, failing where the step does not apply to it.
fn print_answer(step: &str, top: &Path, file: &Path) -> ExitCode {
    let path = std::fs::canonicalize(file).unwrap_or_else(|_| file.to_path_buf());
    match answer_of(step, top, &path) {
        ComparisonAnswer::Made(text) => {
            println!("{text}");
            ExitCode::SUCCESS
        }
        ComparisonAnswer::NotApplicable => ExitCode::FAILURE,
    }
}

/// An answer to record as approved: the set's place, its bytes and llamatron's answer for it, none where the step no
/// longer applies to the set.
struct Approval {
    key: String,
    bytes: Vec<u8>,
    answer: Option<String>,
}

/// One comparison as it runs: what was asked, where, the answers it holds sets to, and the counts it reports.
struct Comparison {
    request: ComparisonRequest,
    top: PathBuf,
    stored: ApprovedAnswers,
    differing: usize,
    skipped: usize,
    total: usize,
    unheld: Vec<(PathBuf, String)>,
    recorded: Vec<Approval>,
}

impl Comparison {
    fn new(request: ComparisonRequest, top: PathBuf) -> Comparison {
        let stored = ApprovedAnswers::at(top.join(OWN_ANSWERS));
        Comparison {
            request,
            top,
            stored,
            differing: 0,
            skipped: 0,
            total: 0,
            unheld: Vec::new(),
            recorded: Vec::new(),
        }
    }

    /// Count one set's answer against its approved one, a set whose answer was never made unheld.
    fn count(&mut self, set: &ComparedSet, answer: Option<&ComparisonAnswer>) {
        self.total += 1;
        let approved = self
            .stored
            .approved(&set.key, self.request.step, &set.bytes);
        match answer {
            Some(ComparisonAnswer::Made(made)) => self.count_made(set, made, approved),
            Some(ComparisonAnswer::NotApplicable) if approved.is_none() => self.skipped += 1,
            Some(ComparisonAnswer::NotApplicable) if self.request.record => self.approve(set, None),
            Some(ComparisonAnswer::NotApplicable) => {
                self.leave_unheld(set, MSG_STEP_NO_LONGER_APPLIES);
            }
            None => self.leave_unheld(set, MSG_NO_ANSWER_MADE),
        }
    }

    fn leave_unheld(&mut self, set: &ComparedSet, why: &str) {
        self.unheld.push((set.path.clone(), why.to_string()));
    }

    fn approve(&mut self, set: &ComparedSet, answer: Option<String>) {
        self.recorded.push(Approval {
            key: set.key.clone(),
            bytes: set.bytes.clone(),
            answer,
        });
    }

    /// Count an answer made: recorded where recording is asked for, and unheld where none is approved or a demo
    /// fails.
    fn count_made(&mut self, set: &ComparedSet, made: &str, approved: Option<StoredAnswer>) {
        let failed = made.starts_with(FAILED);
        let demo_failing = set.path.starts_with(self.top.join(EXAMPLES)) && failed;
        if self.request.record && !demo_failing {
            self.approve(set, Some(made.to_string()));
            return;
        }
        let Some(held) = approved.filter(|_| !demo_failing) else {
            self.leave_unheld(set, if failed { made } else { MSG_NO_ANSWER_RECORDED });
            return;
        };
        if is_same(self.request.step, &held, made) {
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
        eprintln!("{shown}");
    }

    /// Print what the comparison found, what fails it among the errors, record what it was asked to, and say whether it
    /// passed.
    fn report(&self) -> ExitCode {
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
            eprintln!("{line}");
        }
        println!("{}", self.count_line());
        let compares_nothing = self.compares_nothing();
        if compares_nothing {
            eprintln!("{MSG_COMPARE_NOTHING}");
        }
        if self.differing > 0 || !self.unheld.is_empty() || compares_nothing {
            return ExitCode::FAILURE;
        }
        ExitCode::SUCCESS
    }

    /// How many sets were held to an approved answer.
    fn compared(&self) -> usize {
        self.total - self.skipped - self.unheld.len() - self.recorded.len()
    }

    /// Whether no set was held to an answer or had one recorded, unless the examples --only names are none of the
    /// step's.
    fn compares_nothing(&self) -> bool {
        let names_other_examples = self.request.only.is_some()
            && !examples_named(&self.top, &self.request, &EXAMPLE_SUFFIXES).is_empty();
        self.compared() == 0 && self.recorded.is_empty() && !names_other_examples
    }

    /// How many of the sets compared differ, and how many the step does not apply to.
    fn count_line(&self) -> String {
        let counts = [
            (fill::COUNT, self.differing.into()),
            (fill::TOTAL, self.compared().into()),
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

#[cfg(test)]
mod tests {
    use super::*;

    /// A set whose WAV answer is recorded, played on the built-in synths alone, and a set of no example.
    const WITH_WAV_ANSWER: &str = "examples/by_genre/video_game/duck_blur.yml";
    const NO_EXAMPLE: &str = "no such example";

    /// A comparison of the WAV step, over the examples a text names or over all.
    fn wav_comparison(only: Option<&str>) -> Comparison {
        let request = ComparisonRequest {
            step: commands::WAV,
            only: only.map(str::to_string),
            record: false,
            printed: None,
        };
        Comparison::new(request, top())
    }

    #[test]
    fn a_set_with_a_recorded_answer_that_gives_none_fails_the_comparison() {
        let set = ComparedSet::read(&top(), top().join(WITH_WAV_ANSWER));
        for answer in [None, Some(&ComparisonAnswer::NotApplicable)] {
            let mut comparison = wav_comparison(Some(WITH_WAV_ANSWER));
            comparison.count(&set, answer);
            assert_eq!(comparison.unheld.len(), 1);
            assert_eq!(comparison.report(), ExitCode::FAILURE);
        }
    }

    /// A comparison that holds no set to an answer fails, unless it was asked only for examples its step has none of.
    #[test]
    fn a_comparison_of_nothing_fails() {
        assert_eq!(wav_comparison(None).report(), ExitCode::FAILURE);
        let misspelled = wav_comparison(Some(NO_EXAMPLE));
        assert_eq!(misspelled.report(), ExitCode::FAILURE);
        let of_other_steps = wav_comparison(Some(WITH_WAV_ANSWER));
        assert_eq!(of_other_steps.report(), ExitCode::SUCCESS);
    }
}
