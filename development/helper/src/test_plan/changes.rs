// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What has changed since the branch left main, and what the check says that it runs for it.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use llamatron_strings::named;
use llamatron_strings::text::fill;

use super::plan::Plan;
use super::read_digests::ReadDigests;
use super::selection::StepChoice;
use crate::constants::records::{PAGE_FILES, WINDOW_PACKAGE};
use crate::constants::test_plan::{DIFF, TAKE_PICTURES};
use crate::constants::worktrees::{MAIN_BRANCH, OPTIONS_END};
use crate::program_output::git;
use crate::recorded_passes::package_of;
use crate::records::{PictureFolder, WindowRecord};
use crate::text::{
    ERR_NO_SUCH_CRATE, MSG_CHANGED_FILES, MSG_NOTHING_CHANGED, MSG_ONLY_LINTS, MSG_RUN_STEPS,
    MSG_STEPS_PASSED, MSG_TESTS_OF_CRATES,
};
use crate::workspace::PROGRAM_SOURCE;

/// The files at or under some paths that differ from where the branch left main, committed or not.
fn changed_files(top: &Path, paths: &[&str]) -> Result<BTreeSet<String>, String> {
    let left_main = git(top, &["merge-base", "HEAD", MAIN_BRANCH])?;
    let list = |command: &[&str]| git(top, &[command, &[OPTIONS_END], paths].concat());
    let differing = list(&[DIFF, "--name-only", &left_main])?;
    let untracked = list(&["ls-files", "--others", "--exclude-standard"])?;
    let files = differing.lines().chain(untracked.lines());
    Ok(files.map(str::to_string).collect())
}

/// How many of the checked files have changed, and in which crates and folders.
pub(super) fn said_changes(plan: &Plan, top: &Path) -> Result<String, String> {
    let checked: Vec<&str> = plan.checked_files.iter().map(String::as_str).collect();
    let files = changed_files(top, &checked)?;
    if files.is_empty() {
        return Ok(MSG_NOTHING_CHANGED.to_string());
    }
    let folders: BTreeSet<&str> = files.iter().map(|file| folder_of(file)).collect();
    let folders: Vec<&str> = folders.into_iter().collect();
    let words = [
        (fill::COUNT, files.len().into()),
        (fill::NAME, folders.join(", ").into()),
    ];
    Ok(named(MSG_CHANGED_FILES, &words))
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

/// Which tests and which of the steps that a pass can leave out run, and which of these steps passed before. Those of
/// one group are counted, and the steps that run every time are not named.
pub(super) fn said_steps(choices: &[StepChoice<'_>], programs: &[&str]) -> String {
    let packages: BTreeSet<&str> = programs.iter().map(|name| package_of(name)).collect();
    let mut runs = Vec::new();
    if !packages.is_empty() {
        let count = [(fill::COUNT, packages.len().into())];
        runs.push(named(MSG_TESTS_OF_CRATES, &count));
    }
    runs.extend(groups(choices, |choice| choice.command.is_ok()));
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

/// The record of the window that a stage makes of the files as they are now, with pictures where a file of the page
/// itself has changed.
pub(super) fn windows_record(
    plan: &Plan,
    stage: &str,
    top: &Path,
    digests: &ReadDigests<'_>,
) -> Result<WindowRecord, String> {
    let tests = digests.of_test_programs().get(WINDOW_PACKAGE);
    let tests = tests.ok_or_else(|| format!("{ERR_NO_SUCH_CRATE}{WINDOW_PACKAGE}"))?;
    let steps = plan.steps_of(stage);
    let walks = steps.iter().find(|step| step.is_given(TAKE_PICTURES));
    let has_page_changed = !changed_files(top, &[PAGE_FILES])?.is_empty();
    let pictures = match walks {
        Some(walks) if has_page_changed => Some(match digests.of_step(walks)? {
            Some(digest) => PictureFolder::of_record(&digest),
            None => PictureFolder::of_asked_walks(top),
        }),
        _ => None,
    };
    Ok(WindowRecord::new(tests, pictures))
}
