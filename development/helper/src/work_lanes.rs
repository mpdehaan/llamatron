// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The work lanes, of which one at most is open for work on code: opening it, its worktree made in the main checkout's
//! scratch/worktrees/ where it has none, and closing it, its record, a file in the main checkout's scratch folder that
//! names it, and the lane a folder belongs to.

use std::ffi::OsStr;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use llamatron_checks::command_line::MISUSED;
use llamatron_strings::named;
use llamatron_strings::text::fill;

use crate::constants::shell_command::{OPEN_LANE_FILE, SCRATCH, WORKTREES};
use crate::constants::worktrees::{
    ADD, BRANCHES, BRANCH_IS_THERE, COUNT_COMMITS_APART, FILES_NOT_COMMITTED, LANE, MAIN_BRANCH,
    MOVE_FORWARD, NEW_BRANCH, QUIET, WORKTREE,
};
use crate::program_output::git;
use crate::shell_command::repository;
use crate::text::{
    MSG_LANE_CLOSED, MSG_LANE_NOT_A_NAME, MSG_LANE_OPEN, MSG_LANE_OTHER_NAME, MSG_LANE_UNMADE,
    MSG_LANE_UNMERGED,
};

/// The file git leaves at the top of each worktree.
const GIT_FILE: &str = ".git";

/// Open the lane named in the place of the one that is open, making its worktree where it has none.
pub(crate) fn open_lane(arguments: &[String]) -> ExitCode {
    change_lane(arguments, WorkLanes::open, MSG_LANE_OPEN)
}

/// Close the lane named.
pub(crate) fn close_lane(arguments: &[String]) -> ExitCode {
    change_lane(arguments, WorkLanes::close, MSG_LANE_CLOSED)
}

/// Change the lane named, saying what it then is, or why it was refused.
fn change_lane(
    arguments: &[String],
    change: fn(&WorkLanes, &str) -> Result<(), LaneError>,
    done: &str,
) -> ExitCode {
    let [lane] = arguments else {
        return ExitCode::from(MISUSED);
    };
    match change(&WorkLanes::of_this_build(), lane) {
        Ok(()) => {
            println!("{}", named(done, &[(fill::NAME, lane.as_str().into())]));
            ExitCode::SUCCESS
        }
        Err(problem) => {
            eprintln!("{}", problem.message(lane));
            ExitCode::FAILURE
        }
    }
}

/// How many commits main has that the branch of a worktree has not, and how many that branch has that main has not.
pub(crate) struct CommitsApart {
    pub(crate) on_main: usize,
    pub(crate) above_main: usize,
}

impl CommitsApart {
    pub(crate) fn from_git(worktree: &Path) -> Result<CommitsApart, String> {
        let counted = git(worktree, &COUNT_COMMITS_APART)?;
        let mut counts = counted.split_whitespace().map(str::parse);
        let mut count = || counts.next().and_then(Result::ok);
        let on_main = count().ok_or_else(|| counted.clone())?;
        let above_main = count().ok_or_else(|| counted.clone())?;
        Ok(CommitsApart {
            on_main,
            above_main,
        })
    }
}

/// Why a lane was not opened or closed.
#[derive(Debug)]
pub(crate) enum LaneError {
    /// The open lane, whose worktree has this many commits that main has not, and this many files not committed.
    Unmerged(String, usize, usize),
    NotAName,
    /// It has no worktree, and its name is not the one that a new one has.
    OtherName,
    Unmade(String),
    Unwritten(std::io::Error),
}

impl LaneError {
    /// What is said of the lane asked for.
    fn message(&self, lane: &str) -> String {
        let name = (fill::NAME, lane.into());
        match self {
            LaneError::Unmerged(open, commits, files) => named(
                MSG_LANE_UNMERGED,
                &[
                    name,
                    (fill::OTHER, open.as_str().into()),
                    (fill::COUNT, (*commits).into()),
                    (fill::MORE, (*files).into()),
                ],
            ),
            LaneError::NotAName => named(MSG_LANE_NOT_A_NAME, &[name]),
            LaneError::OtherName => named(MSG_LANE_OTHER_NAME, &[name]),
            LaneError::Unmade(said) => named(
                MSG_LANE_UNMADE,
                &[name, (fill::ERROR, said.as_str().into())],
            ),
            LaneError::Unwritten(problem) => format!("{lane}: {problem}"),
        }
    }
}

/// The lanes of a repository, by the folder of its main checkout.
pub(crate) struct WorkLanes {
    main: PathBuf,
}

impl WorkLanes {
    pub(crate) fn new(main: PathBuf) -> WorkLanes {
        WorkLanes { main }
    }

    /// The lanes of the repository whose build folder this program is in, in its main checkout or in one of its
    /// worktrees.
    pub(crate) fn of_this_build() -> WorkLanes {
        WorkLanes::new(main_checkout(&repository()))
    }

    /// The lane whose worktree's build folder this program is in, or main's name where it is in the main checkout's.
    pub(crate) fn lane_of_this_build() -> String {
        let lanes = WorkLanes::of_this_build();
        let own_lane = lanes.lane_of(&repository());
        own_lane.unwrap_or_else(|| MAIN_BRANCH.to_string())
    }

    /// The main checkout.
    pub(crate) fn main(&self) -> &Path {
        &self.main
    }

    /// The lane whose worktree a folder is in, a worktree in that one's own scratch folder counted to it;
    /// None in the main checkout and outside the repository.
    pub(crate) fn lane_of(&self, folder: &Path) -> Option<String> {
        let inside = folder.strip_prefix(self.worktrees()).ok()?;
        let lane = inside.components().next()?;
        Some(lane.as_os_str().to_string_lossy().to_string())
    }

    /// The copy of the repository that a path is in: the worktree of a lane, or else the main checkout.
    pub(crate) fn copy_of(&self, path: &Path) -> PathBuf {
        let worktree = self.lane_of(path).map(|lane| self.worktree(&lane));
        worktree.unwrap_or_else(|| self.main.clone())
    }

    /// A lane's worktree.
    pub(crate) fn worktree(&self, lane: &str) -> PathBuf {
        self.worktrees().join(lane)
    }

    pub(crate) fn is_open(&self, lane: &str) -> bool {
        self.open_name().is_some_and(|open| open == lane)
    }

    /// Whether a lane is open.
    pub(crate) fn has_open(&self) -> bool {
        self.open_name().is_some()
    }

    /// Whether a folder is in the worktree of the open lane.
    pub(crate) fn is_in_open_lane(&self, folder: &Path) -> bool {
        self.lane_of(folder).is_some_and(|lane| self.is_open(&lane))
    }

    /// The name of the open lane.
    pub(crate) fn open_name(&self) -> Option<String> {
        fs::read_to_string(self.record()).ok()
    }

    /// Open a lane named as one folder, making its worktree where it has none, in the place of the one that is open,
    /// which is refused where main has not all of that one's work. A branch with no work of its own is moved forward to
    /// main; one with work of its own is left as it is.
    pub(crate) fn open(&self, lane: &str) -> Result<(), LaneError> {
        if !is_lane_name(lane) {
            return Err(LaneError::NotAName);
        }
        if let Some(open) = self.open_name().filter(|open| self.has_worktree(open)) {
            self.refuse_unmerged(&open)?;
        }
        if !self.has_worktree(lane) {
            self.make_worktree(lane)?;
        }
        if self.refuse_unmerged(lane).is_ok() {
            let forward = [&MOVE_FORWARD[..], &[MAIN_BRANCH]].concat();
            git(&self.worktree(lane), &forward).map_err(LaneError::Unmade)?;
        }
        fs::write(self.record(), lane).map_err(LaneError::Unwritten)
    }

    /// Refuse a lane whose worktree has commits that main has not, or files that are not committed.
    fn refuse_unmerged(&self, lane: &str) -> Result<(), LaneError> {
        let worktree = self.worktree(lane);
        let commits = CommitsApart::from_git(&worktree).map_err(LaneError::Unmade)?;
        let files = git(&worktree, &FILES_NOT_COMMITTED).map_err(LaneError::Unmade)?;
        match (commits.above_main, files.lines().count()) {
            (0, 0) => Ok(()),
            (commits, files) => Err(LaneError::Unmerged(lane.to_string(), commits, files)),
        }
    }

    /// Close a lane; one that is not open stays closed.
    pub(crate) fn close(&self, lane: &str) -> Result<(), LaneError> {
        if !self.is_open(lane) {
            return Ok(());
        }
        fs::remove_file(self.record()).map_err(LaneError::Unwritten)
    }

    fn has_worktree(&self, lane: &str) -> bool {
        names_in(&self.worktrees()).iter().any(|name| name == lane)
            && self.worktrees().join(lane).join(GIT_FILE).exists()
    }

    /// Make the worktree of the one lane that has a name for it, in scratch/worktrees/, on the lane's branch where it is
    /// there already, or else on a new branch of the lane's name, made from main.
    fn make_worktree(&self, lane: &str) -> Result<(), LaneError> {
        if lane != LANE {
            return Err(LaneError::OtherName);
        }
        let place = self.worktree(lane);
        let branch = format!("{BRANCHES}{lane}");
        let mut arguments: Vec<&OsStr> = vec![WORKTREE.as_ref(), ADD.as_ref(), QUIET.as_ref()];
        if self.has_branch(&branch) {
            arguments.extend([place.as_os_str(), lane.as_ref()]);
        } else {
            arguments.extend([NEW_BRANCH.as_ref(), lane.as_ref(), place.as_os_str()]);
            arguments.push(MAIN_BRANCH.as_ref());
        }
        git(&self.main, &arguments).map_err(LaneError::Unmade)?;
        Ok(())
    }

    /// Whether the main checkout's repository has a branch, by its full name.
    fn has_branch(&self, branch: &str) -> bool {
        let mut arguments: Vec<&OsStr> = BRANCH_IS_THERE.iter().map(OsStr::new).collect();
        arguments.push(branch.as_ref());
        git(&self.main, &arguments).is_ok()
    }

    fn worktrees(&self) -> PathBuf {
        self.main.join(SCRATCH).join(WORKTREES)
    }

    /// The file that names the open lane.
    pub(crate) fn record(&self) -> PathBuf {
        self.main.join(SCRATCH).join(OPEN_LANE_FILE)
    }
}

/// The main checkout of a copy of the repository, by its top folder: the folder above the outermost scratch folder's
/// worktrees, or, outside every worktree, the copy itself.
fn main_checkout(top: &Path) -> PathBuf {
    let worktrees = Path::new(SCRATCH).join(WORKTREES);
    let outermost = top
        .ancestors()
        .filter(|folder| folder.ends_with(&worktrees))
        .last();
    let main = outermost.and_then(Path::parent).and_then(Path::parent);
    main.unwrap_or(top).to_path_buf()
}

/// Whether a lane's name is the name of one folder: never empty, `..`, or a path of several folders.
fn is_lane_name(lane: &str) -> bool {
    Path::new(lane).file_name().is_some_and(|name| name == lane)
}

/// The names of what a folder contains, in order; none where the folder is not there.
fn names_in(folder: &Path) -> Vec<String> {
    let entries = fs::read_dir(folder).into_iter().flatten().flatten();
    let mut names: Vec<String> = entries
        .map(|entry| entry.file_name().to_string_lossy().to_string())
        .collect();
    names.sort();
    names
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shell_command::testing::{commit_once, run_git, test_repository};

    const NEXT_LANE: &str = testing::LANES[1];
    const ADDED: &str = "added.txt";

    /// A repository with the lane open, and beside it the worktree of another lane that can be opened.
    fn open_lane_and_next(name: &str) -> WorkLanes {
        let main = test_repository(name);
        commit_once(&main);
        let lanes = WorkLanes::new(main);
        lanes.open(LANE).expect("the first lane opens");
        let next = lanes.worktree(NEXT_LANE);
        let place = next.to_string_lossy();
        let add_worktree = [WORKTREE, ADD, QUIET, NEW_BRANCH, NEXT_LANE, &place];
        run_git(lanes.main(), &add_worktree);
        lanes
    }

    #[test]
    fn a_lane_with_work_that_main_has_not_stays_open_until_main_has_it() {
        let lanes = open_lane_and_next("lanes-opened");
        let worktree = lanes.worktree(LANE);
        fs::write(worktree.join(ADDED), LANE).expect("the file is written");
        let not_committed = lanes.open(NEXT_LANE);
        assert!(matches!(not_committed, Err(LaneError::Unmerged(_, 0, 1))));
        run_git(&worktree, &[ADD, ADDED]);
        commit_once(&worktree);
        let not_merged = lanes.open(NEXT_LANE);
        assert!(matches!(not_merged, Err(LaneError::Unmerged(_, 1, 0))));
        assert!(lanes.is_open(LANE));
        run_git(lanes.main(), &[&MOVE_FORWARD[..], &[LANE]].concat());
        lanes.open(NEXT_LANE).expect("the next lane opens");
        assert!(lanes.is_open(NEXT_LANE));
    }
}

#[cfg(test)]
pub(crate) mod testing {
    use super::*;
    use crate::shell_command::testing::tests_folder;

    mod test_names {
        pub(super) const FIRST: &str = "lane";
        pub(super) const SECOND: &str = "lane2";
    }
    use test_names::{FIRST, SECOND};

    /// The lanes a test's main checkout has worktrees for.
    pub(crate) const LANES: [&str; 2] = [FIRST, SECOND];

    /// A main checkout a test makes anew, under a folder name of its own, with a worktree for each lane and none open.
    pub(crate) fn test_lanes(name: &str) -> WorkLanes {
        let main = tests_folder().join(name);
        if main.exists() {
            fs::remove_dir_all(&main).expect("the last run's checkout is removed");
        }
        let lanes = WorkLanes::new(main);
        for lane in LANES {
            let worktree = lanes.worktrees().join(lane);
            fs::create_dir_all(&worktree).expect("the worktree's folder is made");
            fs::write(worktree.join(GIT_FILE), "").expect("the worktree's git file is made");
        }
        lanes
    }

    /// Record a lane as open whose worktree is not one of git's.
    pub(crate) fn record_open(lanes: &WorkLanes, lane: &str) {
        fs::write(lanes.record(), lane).expect("the open lane is recorded");
    }
}
