// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Says the state of the open lane and of the main checkout, judged by the same code as a landing, and what may be done
//! now. It changes nothing.

use std::path::Path;
use std::process::ExitCode;

use llamatron_strings::named;
use llamatron_strings::text::fill;

use super::disk_use::MadeSize;
use super::landing::{checked_out_branch, refuse_unready};
use super::plan::Plan;
use super::read_digests::ReadDigests;
use super::{time_of_pass, with_plan_of};
use crate::check_runs::CheckRuns;
use crate::constants::test_plan::{CHECK, CHECK_LOCK, COMMITS_ABOVE_MAIN, LANDING_LOCK};
use crate::constants::worktrees::FILES_NOT_COMMITTED;
use crate::fresh::newer_than_build;
use crate::program_output::git;
use crate::recorded_passes::recorded_pass;
use crate::run_lock::is_taken;
use crate::test_times::exit_code;
use crate::text::{
    MSG_ABOVE_MAIN, MSG_BRANCH_HAS_MAIN, MSG_CHECK_FIRST, MSG_CHECK_NOT_PASSED, MSG_CHECK_RUNS,
    MSG_EVERYTHING_PASSED, MSG_LANDING_REBASES, MSG_LANDING_RUNS, MSG_LANE_FILES,
    MSG_MADE_FILES_SIZE, MSG_MAIN_FILES, MSG_MAIN_MOVED, MSG_NOTHING_RUNS, MSG_NOTHING_TO_MERGE,
    MSG_NO_LANE_OPEN, MSG_OPEN_LANE_IS, MSG_PROGRAM_IS_NEW, MSG_PROGRAM_OLDER, MSG_READY_TO_MERGE,
};
use crate::work_lanes::{CommitsApart, WorkLanes};

/// Say the state of the open lane, or, where none is open, that of the main checkout alone.
pub(crate) fn show_lane(_: &[String]) -> ExitCode {
    let lanes = WorkLanes::of_this_build();
    let Some(lane) = lanes.open_name() else {
        return exit_code(state_of_main(lanes.main()).map(|state| {
            println!("{state}\n{MSG_NO_LANE_OPEN}");
            ExitCode::SUCCESS
        }));
    };
    with_plan_of(&lanes.worktree(&lane), |worktree, plan| {
        let state = OpenLaneState::from_disk(lanes.main(), worktree, plan)?;
        println!("{}", state.text(lanes.main(), worktree)?);
        println!("{}", CheckRuns::of_lane(lanes.main(), &lane).counts());
        println!("{}", state.next_step());
        Ok(ExitCode::SUCCESS)
    })
}

/// What a landing of the open lane's branch asks.
struct OpenLaneState<'folders> {
    branch: String,
    commits: CommitsApart,
    /// When the whole check passed on the files as they are.
    pass: Option<String>,
    size: MadeSize<'folders>,
    /// What runs in the lane, or a landing.
    runs: Option<&'static str>,
    /// Why a landing would refuse the branch, before it checks it.
    refusal: Option<String>,
}

impl<'folders> OpenLaneState<'folders> {
    fn from_disk(
        main: &'folders Path,
        worktree: &'folders Path,
        plan: &Plan,
    ) -> Result<OpenLaneState<'folders>, String> {
        let everything = ReadDigests::new(plan, worktree)?.of_stage_now(CHECK);
        let size = MadeSize::from_disk(main, worktree)?;
        let refusal = refuse_unready(worktree, plan).and_then(|()| size.refuse_too_large());
        let runs = if is_taken(main, LANDING_LOCK) {
            Some(MSG_LANDING_RUNS)
        } else {
            is_taken(worktree, CHECK_LOCK).then_some(MSG_CHECK_RUNS)
        };
        Ok(OpenLaneState {
            branch: checked_out_branch(worktree)?,
            commits: CommitsApart::from_git(worktree)?,
            pass: recorded_pass(&everything),
            size,
            runs,
            refusal: refusal.err(),
        })
    }

    fn text(&self, main: &Path, worktree: &Path) -> Result<String, String> {
        let on_main = match self.commits.on_main {
            0 => MSG_BRANCH_HAS_MAIN.to_string(),
            count => named(MSG_MAIN_MOVED, &[(fill::COUNT, count.into())]),
        };
        let above = [(fill::COUNT, self.commits.above_main.into())];
        let pass = match &self.pass {
            Some(pass) => named(
                MSG_EVERYTHING_PASSED,
                &[(fill::TIME, time_of_pass(pass)?.into())],
            ),
            None => MSG_CHECK_NOT_PASSED.to_string(),
        };
        let lane = [
            (fill::PATH, worktree.display().to_string().into()),
            (fill::NAME, self.branch.as_str().into()),
        ];
        let lines = [
            named(MSG_OPEN_LANE_IS, &lane),
            on_main,
            named(MSG_ABOVE_MAIN, &above) + &indented(&git(worktree, &COMMITS_ABOVE_MAIN)?),
            not_committed(MSG_LANE_FILES, worktree)?,
            pass,
            state_of_main(main)?,
            format!("{MSG_MADE_FILES_SIZE}{}", self.size.text()),
            self.runs.unwrap_or(MSG_NOTHING_RUNS).to_string(),
        ];
        Ok(lines.join("\n"))
    }

    /// The first thing that prevents the merge, or that nothing does.
    fn next_step(&self) -> &str {
        let refusal = self.refusal.as_deref().and_then(|why| why.lines().next());
        let is_merged = self.commits.above_main == 0;
        let steps = [
            self.runs,
            refusal,
            is_merged.then_some(MSG_NOTHING_TO_MERGE),
            (self.commits.on_main > 0).then_some(MSG_LANDING_REBASES),
            self.pass.is_none().then_some(MSG_CHECK_FIRST),
        ];
        steps
            .into_iter()
            .flatten()
            .next()
            .unwrap_or(MSG_READY_TO_MERGE)
    }
}

/// Whether the program in the main checkout is older than its code, and the main checkout's files not committed.
fn state_of_main(main: &Path) -> Result<String, String> {
    let program = match newer_than_build(main) {
        Some(file) => named(
            MSG_PROGRAM_OLDER,
            &[(fill::FILE, file.display().to_string().into())],
        ),
        None => MSG_PROGRAM_IS_NEW.to_string(),
    };
    let files = not_committed(MSG_MAIN_FILES, main)?;
    Ok(format!("{program}\n{files}"))
}

/// How many files of a copy of the repository are not committed, and which.
fn not_committed(text: &str, top: &Path) -> Result<String, String> {
    let files = git(top, &FILES_NOT_COMMITTED)?;
    let count = [(fill::COUNT, files.lines().count().into())];
    Ok(named(text, &count) + &indented(&files))
}

/// The lines of a text that are not empty, each on a line of its own below what is before them.
fn indented(text: &str) -> String {
    text.lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(|line| format!("\n  {line}"))
        .collect()
}
