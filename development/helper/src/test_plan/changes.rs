// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What has changed since check-changes last passed in the lane, and what the check says that it runs for it. Git
//! compares what the files contain, so that a file changed and changed back does not count.

use std::collections::BTreeMap;
use std::path::Path;

use llamatron_strings::named;
use llamatron_strings::text::fill;

use super::plan::Plan;
use super::read_digests::ReadDigests;
use super::selection::StepChoice;
use crate::check_runs::CheckRuns;
use crate::constants::records::{PAGE_FILES, TOURS_PROGRAM, WINDOW_PACKAGE};
use crate::constants::test_plan::DIFF;
use crate::constants::worktrees::{MAIN_BRANCH, OPTIONS_END};
use crate::program_output::git;
use crate::records::WindowRecord;
use crate::shared_records::SharedRecords;
use crate::text::{
    ERR_NO_SUCH_CRATE, MSG_CHANGED_SINCE_MAIN, MSG_CHANGED_SINCE_PASS, MSG_MORE_FILES,
    MSG_NO_FILE_CHANGED, MSG_ONLY_LINTS, MSG_RUN_STEPS, MSG_STEPS_PASSED,
};
use crate::workspace::PROGRAM_SOURCE;

/// The most changed files that the check names.
const MOST_NAMED: usize = 20;

/// The checked files that changed since check-changes last passed in the lane, or since the branch left main where it
/// has not passed since then, each with the crate that it is in.
pub(super) fn said_changes(
    plan: &Plan,
    top: &Path,
    digests: &ReadDigests<'_>,
) -> Result<String, String> {
    let checked: Vec<&str> = plan.checked_files.iter().map(String::as_str).collect();
    let stamp = &digests.files().stamp;
    let passed = CheckRuns::of_this_build().last_changes_passed();
    // Git may have deleted the files of a pass of long ago, which no commit has.
    let since_pass = passed.and_then(|passed| changed_files(top, &passed, stamp, &checked).ok());
    let (files, text) = match since_pass {
        Some(files) => (files, MSG_CHANGED_SINCE_PASS),
        None => {
            let left_main = git(top, &["merge-base", "HEAD", MAIN_BRANCH])?;
            let files = changed_files(top, &left_main, stamp, &checked)?;
            (files, MSG_CHANGED_SINCE_MAIN)
        }
    };
    if files.is_empty() {
        return Ok(format!("{text}{MSG_NO_FILE_CHANGED}"));
    }
    Ok(format!("{text}{}{}", files.len(), listed(&files)))
}

/// The files at or under some paths that differ between two trees or commits, a file that moved by both its paths.
pub(super) fn changed_files(
    top: &Path,
    before: &str,
    after: &str,
    paths: &[&str],
) -> Result<Vec<String>, String> {
    let command = ["-c", "core.quotePath=false", DIFF, "--name-only"];
    let compared = ["--no-renames", before, after, OPTIONS_END];
    let differing = git(top, &[&command[..], &compared, paths].concat())?;
    Ok(differing.lines().map(str::to_string).collect())
}

/// The first of some files, a line each with its crate, and how many more there are.
fn listed(files: &[String]) -> String {
    let shown = &files[..files.len().min(MOST_NAMED)];
    let width = shown.iter().map(String::len).max().unwrap_or_default();
    let mut lines = String::new();
    for file in shown {
        lines.push_str(&format!("\n  {file:<width$}  {}", folder_of(file)));
    }
    if files.len() > shown.len() {
        let more = [(fill::COUNT, (files.len() - shown.len()).into())];
        lines.push_str(&named(MSG_MORE_FILES, &more));
    }
    lines
}

/// The crate's folder in the program's source that a file is in, or else the top folder that it is in.
fn folder_of(file: &str) -> &str {
    let mut parts = file.split('/');
    let first = parts.next().unwrap_or(file);
    let crates_folder = parts.next().filter(|_| parts.next().is_some());
    crates_folder
        .filter(|_| first == PROGRAM_SOURCE)
        .unwrap_or(first)
}

/// Which of the steps that a pass can leave out run, and which of them passed before. Those of one group are counted,
/// and the steps that run every time are not named.
pub(super) fn said_steps(choices: &[StepChoice<'_>]) -> String {
    let mut runs = groups(choices, |choice| choice.command.is_ok());
    if runs.is_empty() {
        runs.push(MSG_ONLY_LINTS.to_string());
    }
    let mut said = format!("{MSG_RUN_STEPS}{}", runs.join(", "));
    let passed = groups(choices, |choice| choice.command.is_err());
    if !passed.is_empty() {
        said.push_str(&format!("{MSG_STEPS_PASSED}{}", passed.join(", ")));
    }
    said
}

/// The groups of the steps with a digest that a question is true of, each by its name, after how many of its steps
/// there are where they are several.
fn groups(choices: &[StepChoice<'_>], is_wanted: impl Fn(&StepChoice<'_>) -> bool) -> Vec<String> {
    let mut counts: BTreeMap<&str, usize> = BTreeMap::new();
    for choice in choices.iter().filter(|choice| choice.digest.is_some()) {
        if is_wanted(choice) {
            *counts.entry(&choice.step.group).or_default() += 1;
        }
    }
    let said = counts.into_iter().map(|(group, count)| match count {
        1 => group.replace('_', " "),
        _ => format!("{count} {group}"),
    });
    said.collect()
}

/// The record of the window as the files are now. The tours take pictures where a file of the page itself has changed
/// since the branch left main.
pub(super) fn windows_record(
    top: &Path,
    digests: &ReadDigests<'_>,
) -> Result<WindowRecord, String> {
    let digest_of = |program: &str| {
        let digest = digests.of_test_programs().get(program);
        digest.ok_or_else(|| format!("{ERR_NO_SUCH_CRATE}{program}"))
    };
    let left_main = git(top, &["merge-base", "HEAD", MAIN_BRANCH])?;
    let page_files = changed_files(top, &left_main, &digests.files().stamp, &[PAGE_FILES])?;
    let tours = digest_of(TOURS_PROGRAM)?;
    let tours = (!page_files.is_empty()).then_some(tours.as_str());
    let tests = digest_of(WINDOW_PACKAGE)?;
    Ok(WindowRecord::new(
        SharedRecords::of_this_build(),
        top,
        tests,
        tours,
    ))
}
