// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What the commit script asks before it commits: that every changed file that the check reads is among the files to
//! commit, and that check-changes passes on them, or on main the whole check.

use std::path::Path;
use std::process::ExitCode;

use llamatron_checks::command_line::MISUSED;
use llamatron_strings::named;
use llamatron_strings::text::fill;

use super::changes::changed_files;
use super::checked_files::{is_under, CheckedFiles};
use super::landing::checked_out_branch;
use super::plan::Plan;
use super::{check, with_plan};
use crate::constants::test_plan::{CHECK, CHECK_CHANGES};
use crate::constants::worktrees::MAIN_BRANCH;
use crate::text::{ERR_ALSO_CHANGED, ERR_CHECK_FAILED, ERR_NOT_COMMITTED};

/// Refuse a commit of some files where another checked file has changed too, or where the check fails.
pub(crate) fn check_commit(to_commit: &[String]) -> ExitCode {
    if to_commit.is_empty() {
        return ExitCode::from(MISUSED);
    }
    with_plan(|top, plan| {
        refuse_unready(top, plan, to_commit)
            .map(|()| ExitCode::SUCCESS)
            .map_err(|why| format!("{ERR_NOT_COMMITTED}{why}"))
    })
}

fn refuse_unready(top: &Path, plan: &Plan, to_commit: &[String]) -> Result<(), String> {
    let changed = changed_checked_files(top, plan)?;
    let is_named = |file: &str| {
        let mut named = to_commit.iter().map(|named| named.trim_end_matches('/'));
        named.any(|named| is_under(file, named))
    };
    let left_out: Vec<&str> = changed
        .iter()
        .map(String::as_str)
        .filter(|file| !is_named(file))
        .collect();
    if !left_out.is_empty() {
        return Err(format!("{ERR_ALSO_CHANGED}{}", left_out.join(", ")));
    }
    if changed.is_empty() {
        return Ok(());
    }
    let stage = if checked_out_branch(top)? == MAIN_BRANCH {
        CHECK
    } else {
        CHECK_CHANGES
    };
    let failed = check(top, plan, stage)?;
    if failed.is_empty() {
        return Ok(());
    }
    let words = [
        (fill::NAME, stage.replace('_', "-").into()),
        (fill::OTHER, failed.join(", ").into()),
    ];
    Err(named(ERR_CHECK_FAILED, &words))
}

/// The files that the check reads that differ from the last commit, those not tracked and those deleted included.
fn changed_checked_files(top: &Path, plan: &Plan) -> Result<Vec<String>, String> {
    let checked: Vec<&str> = plan.checked_files.iter().map(String::as_str).collect();
    let now = CheckedFiles::from_disk(plan, top)?;
    changed_files(top, "HEAD", &now.stamp, &checked)
}
