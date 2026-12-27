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

use llamatron_strings::named;
use llamatron_strings::text::fill;

use crate::constants::shell_command::{OPEN_LANE_FILE, SCRATCH, WORKTREES};
use crate::constants::worktrees::{
    ADD, BRANCHES, BRANCH_IS_THERE, MAIN_BRANCH, NEW_BRANCH, QUIET, WORKTREE,
};
use crate::program_output::git;
use crate::shell_command::is_in_copy;
use crate::text::{
    MSG_LANE_CLOSED, MSG_LANE_NOT_A_NAME, MSG_LANE_OPEN, MSG_LANE_UNMADE, MSG_OTHER_LANE_OPEN,
};
use crate::MISUSED;

/// The file git leaves at the top of each worktree.
const GIT_FILE: &str = ".git";

/// Open the lane named, where no other is open, making its worktree where it has none.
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

/// Why a lane was not opened or closed.
#[derive(Debug)]
pub(crate) enum LaneError {
    /// The lane that is open.
    OtherOpen(String),
    NotAName,
    Unmade(String),
    Unwritten(std::io::Error),
}

impl LaneError {
    /// What is said of the lane asked for.
    fn message(&self, lane: &str) -> String {
        let name = (fill::NAME, lane.into());
        match self {
            LaneError::OtherOpen(open) => named(
                MSG_OTHER_LANE_OPEN,
                &[name, (fill::OTHER, open.as_str().into())],
            ),
            LaneError::NotAName => named(MSG_LANE_NOT_A_NAME, &[name]),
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

    /// The lanes of the repository this program was built in, in its main checkout or in one of its worktrees.
    pub(crate) fn of_this_build() -> WorkLanes {
        WorkLanes::new(main_checkout(Path::new(env!("CARGO_MANIFEST_DIR"))))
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

    /// Whether a path is in the scratch folder of the main checkout or of a worktree, which git ignores.
    pub(crate) fn is_in_scratch(&self, path: &Path) -> bool {
        path.starts_with(&self.main) && !is_in_copy(path, &self.main)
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
    fn open_name(&self) -> Option<String> {
        fs::read_to_string(self.record()).ok()
    }

    /// Open a lane named as one folder, where no other is open, making its worktree where it has none; one that is
    /// open already stays open.
    pub(crate) fn open(&self, lane: &str) -> Result<(), LaneError> {
        if !is_lane_name(lane) {
            return Err(LaneError::NotAName);
        }
        if let Some(open) = self.open_name().filter(|open| open != lane) {
            return Err(LaneError::OtherOpen(open));
        }
        if !self.has_worktree(lane) {
            self.make_worktree(lane)?;
        }
        fs::write(self.record(), lane).map_err(LaneError::Unwritten)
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

    /// Make a lane's worktree in scratch/worktrees/, on the lane's branch where it is there already, or else on a new
    /// branch of the lane's name, made from main.
    fn make_worktree(&self, lane: &str) -> Result<(), LaneError> {
        let place = self.worktrees().join(lane);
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

    fn record(&self) -> PathBuf {
        self.main.join(SCRATCH).join(OPEN_LANE_FILE)
    }
}

/// The main checkout of the repository a folder is in: the folder above the outermost scratch folder's worktrees,
/// or, outside every worktree, the folder two above, which is the top folder for this crate's.
fn main_checkout(own_crate: &Path) -> PathBuf {
    let worktrees = Path::new(SCRATCH).join(WORKTREES);
    let outermost = own_crate
        .ancestors()
        .filter(|folder| folder.ends_with(&worktrees))
        .last();
    let below_top = outermost.unwrap_or(own_crate);
    let top = below_top.parent().and_then(Path::parent);
    top.unwrap_or(own_crate).to_path_buf()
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
pub(crate) mod testing {
    use super::*;

    mod test_names {
        pub(super) const FIRST: &str = "lane";
        pub(super) const SECOND: &str = "lane2";
    }
    use test_names::{FIRST, SECOND};

    /// The lanes a test's main checkout has worktrees for.
    pub(crate) const LANES: [&str; 2] = [FIRST, SECOND];

    /// A main checkout a test makes anew in the scratch folder, under a folder name of its own, with a worktree for
    /// each lane and none open.
    pub(crate) fn test_lanes(name: &str) -> WorkLanes {
        let top = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let top = top.canonicalize().expect("the top folder is there");
        let main = top.join(SCRATCH).join(name);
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

    impl WorkLanes {
        /// A lane's worktree.
        pub(crate) fn worktree(&self, lane: &str) -> PathBuf {
            self.worktrees().join(lane)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::testing::{test_lanes, LANES};
    use super::*;
    use crate::shell_command::testing::{commit_once, run_git, test_repository};

    #[test]
    fn a_second_lane_is_refused_naming_the_open_one_until_that_one_closes() {
        let lanes = test_lanes("work-lanes-second");
        let [first, second] = LANES;
        lanes.open(first).expect("none is open");
        lanes.open(first).expect("it is open already");
        let refused = lanes.open(second).expect_err("the first is open");
        let said = refused.message(second);
        assert_eq!(said, "lane2 is not opened: lane is open; close it first");
        assert!(lanes.is_open(first) && !lanes.is_open(second));
        lanes.close(first).expect("the lane closes");
        lanes.open(second).expect("the first closed");
        lanes.close(first).expect("a closed lane stays closed");
        assert!(lanes.is_open(second) && !lanes.is_open(first));
    }

    /// A main checkout the test makes anew as a git repository with one commit on main, and no worktree.
    fn test_checkout(name: &str) -> WorkLanes {
        let main = test_repository(name);
        commit_once(&main);
        WorkLanes::new(main)
    }

    /// The branch a worktree is on, and the commit it is at.
    fn branch_and_commit(worktree: &Path) -> (String, String) {
        let current_branch = ["branch", "--show-current"];
        let branch = run_git(worktree, &current_branch);
        (branch, run_git(worktree, &["rev-parse", "HEAD"]))
    }

    #[test]
    fn a_lane_with_no_worktree_is_opened_with_one_made_on_a_new_branch_from_main() {
        let lanes = test_checkout("work-lanes-new-worktree");
        let [_, lane] = LANES;
        lanes.open(lane).expect("the lane opens");
        let main_commit = run_git(lanes.main(), &["rev-parse", MAIN_BRANCH]);
        let made = branch_and_commit(&lanes.worktree(lane));
        let is_open = lanes.is_open(lane);
        fs::remove_dir_all(lanes.main()).expect("the checkout is removed");
        assert_eq!(made, (lane.to_string(), main_commit));
        assert!(is_open);
    }

    #[test]
    fn a_lane_whose_branch_is_there_already_is_opened_with_its_worktree_made_on_that_branch() {
        let lanes = test_checkout("work-lanes-branch-there");
        let [_, lane] = LANES;
        let make_branch = "branch";
        run_git(lanes.main(), &[make_branch, lane]);
        let lane_commit = run_git(lanes.main(), &["rev-parse", lane]);
        commit_once(lanes.main());
        lanes.open(lane).expect("the lane opens");
        let made = branch_and_commit(&lanes.worktree(lane));
        fs::remove_dir_all(lanes.main()).expect("the checkout is removed");
        assert_eq!(made, (lane.to_string(), lane_commit));
    }

    #[test]
    fn a_second_lane_is_refused_without_its_worktree_made() {
        let lanes = test_checkout("work-lanes-second-unmade");
        let [first, second] = LANES;
        lanes.open(first).expect("none is open");
        let refused = lanes.open(second);
        let is_made = lanes.worktree(second).exists();
        fs::remove_dir_all(lanes.main()).expect("the checkout is removed");
        assert!(matches!(refused, Err(LaneError::OtherOpen(_))));
        assert!(!is_made);
    }

    #[test]
    fn a_lane_whose_worktree_git_cannot_make_is_refused_with_what_git_said() {
        let lanes = test_checkout("work-lanes-unmade");
        let name = "lane..2";
        let refused = lanes.open(name).expect_err("git refuses the branch's name");
        let is_open = lanes.is_open(name);
        fs::remove_dir_all(lanes.main()).expect("the checkout is removed");
        let said = refused.message(name);
        let start = "lane..2 is not opened: its worktree in scratch/worktrees/ is not made: fatal:";
        assert!(said.starts_with(start), "{said}");
        assert!(!is_open);
    }

    #[test]
    fn a_name_that_is_not_one_folder_is_refused() {
        let lanes = test_lanes("work-lanes-not-a-name");
        for name in ["", "..", ".", "lane/src", "lane/"] {
            let refused = lanes.open(name).expect_err("it is not one folder's name");
            assert!(matches!(refused, LaneError::NotAName), "{name}");
        }
        assert!(!lanes.has_open());
    }

    #[test]
    fn every_worktree_finds_the_one_main_checkout() {
        let main = Path::new("/home/llamatron");
        for tree in [
            "",
            "scratch/worktrees/lane",
            "scratch/worktrees/lane/scratch/worktrees/before",
        ] {
            let own_crate = main.join(tree).join("development/helper");
            assert_eq!(main_checkout(&own_crate), main, "{tree}");
        }
    }
}
