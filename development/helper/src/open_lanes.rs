// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The work lanes open for work on code, at most three at once: opening one, its worktree made in the main checkout's
//! scratch/worktrees/ where it has none, and closing one, their record, an empty file named for each in the main
//! checkout's scratch folder, and the lane a folder belongs to.

use std::ffi::OsStr;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

use llamatron_strings::named;
use llamatron_strings::text::fill;

use crate::constants::shell_command::{FOLDER_OPTION, GIT, OPEN_LANES, SCRATCH, WORKTREES};
use crate::constants::worktrees::{
    ADD, BRANCHES, BRANCH_IS_THERE, MAIN_BRANCH, NEW_BRANCH, QUIET, WORKTREE,
};
use crate::shell_command::is_in_copy;
use crate::text::{
    MSG_LANE_CLOSED, MSG_LANE_NOT_A_NAME, MSG_LANE_OPEN, MSG_LANE_UNMADE, MSG_NO_LANES,
    MSG_TOO_MANY_LANES,
};
use crate::MISUSED;

/// The most lanes open at once.
const MOST_OPEN: usize = 3;
/// The file git leaves at the top of each worktree.
const GIT_FILE: &str = ".git";
/// What stands between the names of a list.
const BETWEEN_NAMES: &str = ", ";

/// Open the lane named, where fewer than three are open or it is open already, making its worktree where it has none.
pub(crate) fn open_lane(arguments: &[String]) -> ExitCode {
    change_lane(arguments, WorkLanes::open, MSG_LANE_OPEN)
}

/// Close the lane named.
pub(crate) fn close_lane(arguments: &[String]) -> ExitCode {
    change_lane(arguments, WorkLanes::close, MSG_LANE_CLOSED)
}

/// Change the lane named, saying what it then is and which lanes are open, or why it was refused.
fn change_lane(
    arguments: &[String],
    change: fn(&WorkLanes, &str) -> Result<(), LaneError>,
    done: &str,
) -> ExitCode {
    let [lane] = arguments else {
        return ExitCode::from(MISUSED);
    };
    let lanes = WorkLanes::of_this_build();
    match change(&lanes, lane) {
        Ok(()) => {
            println!("{}", lane_message(done, lane, &lanes.open_names()));
            ExitCode::SUCCESS
        }
        Err(problem) => {
            eprintln!("{}", problem.message(lane));
            ExitCode::FAILURE
        }
    }
}

/// A message filled with a lane's name and the names of the lanes that are open.
fn lane_message(message: &str, lane: &str, open: &[String]) -> String {
    let names = if open.is_empty() {
        MSG_NO_LANES.to_string()
    } else {
        open.join(BETWEEN_NAMES)
    };
    named(
        message,
        &[
            (fill::NAME, lane.into()),
            (fill::NAMES, names.into()),
            (fill::COUNT, MOST_OPEN.into()),
        ],
    )
}

/// Why a lane was not opened or closed.
#[derive(Debug)]
pub(crate) enum LaneError {
    TooMany(Vec<String>),
    NotAName,
    Unmade(String),
    Unwritten(std::io::Error),
}

impl LaneError {
    /// What is said of the lane asked for.
    fn message(&self, lane: &str) -> String {
        match self {
            LaneError::TooMany(open) => lane_message(MSG_TOO_MANY_LANES, lane, open),
            LaneError::NotAName => lane_message(MSG_LANE_NOT_A_NAME, lane, &[]),
            LaneError::Unmade(said) => named(
                MSG_LANE_UNMADE,
                &[
                    (fill::NAME, lane.into()),
                    (fill::ERROR, said.as_str().into()),
                ],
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

    /// The lane whose worktree a folder lies in, a worktree standing in that one's own scratch folder counted to it;
    /// None in the main checkout and outside the repository.
    pub(crate) fn lane_of(&self, folder: &Path) -> Option<String> {
        let inside = folder.strip_prefix(self.worktrees()).ok()?;
        let lane = inside.components().next()?;
        Some(lane.as_os_str().to_string_lossy().to_string())
    }

    /// Whether a path lies in the scratch folder of the main checkout or of a worktree, which git ignores.
    pub(crate) fn is_in_scratch(&self, path: &Path) -> bool {
        path.starts_with(&self.main) && !is_in_copy(path, &self.main)
    }

    pub(crate) fn is_open(&self, lane: &str) -> bool {
        self.open_names().iter().any(|open| open == lane)
    }

    /// Whether any lane is open.
    pub(crate) fn has_open(&self) -> bool {
        !self.open_names().is_empty()
    }

    /// Whether a folder lies in the worktree of a lane that is open.
    pub(crate) fn is_in_open_lane(&self, folder: &Path) -> bool {
        self.lane_of(folder).is_some_and(|lane| self.is_open(&lane))
    }

    /// The names of the open lanes, in order.
    fn open_names(&self) -> Vec<String> {
        names_in(&self.record())
    }

    /// Open a lane named as one folder, where fewer than three are open, making its worktree where it has none; one
    /// that is open already stays open.
    pub(crate) fn open(&self, lane: &str) -> Result<(), LaneError> {
        if !is_lane_name(lane) {
            return Err(LaneError::NotAName);
        }
        let open = self.open_names();
        if open.iter().any(|name| name == lane) {
            return Ok(());
        }
        if open.len() >= MOST_OPEN {
            return Err(LaneError::TooMany(open));
        }
        if !self.has_worktree(lane) {
            self.make_worktree(lane)?;
        }
        fs::create_dir_all(self.record()).map_err(LaneError::Unwritten)?;
        fs::write(self.record().join(lane), "").map_err(LaneError::Unwritten)
    }

    /// Close a lane; one that is not open stays closed.
    pub(crate) fn close(&self, lane: &str) -> Result<(), LaneError> {
        if !self.is_open(lane) {
            return Ok(());
        }
        fs::remove_file(self.record().join(lane)).map_err(LaneError::Unwritten)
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
        self.run_git(&arguments)
    }

    /// Whether the main checkout's repository has a branch, by its full name.
    fn has_branch(&self, branch: &str) -> bool {
        let mut arguments: Vec<&OsStr> = BRANCH_IS_THERE.iter().map(OsStr::new).collect();
        arguments.push(branch.as_ref());
        self.run_git(&arguments).is_ok()
    }

    /// Run git in the main checkout; what git says, where it fails.
    fn run_git(&self, arguments: &[&OsStr]) -> Result<(), LaneError> {
        let ran = Command::new(GIT)
            .arg(FOLDER_OPTION)
            .arg(&self.main)
            .args(arguments)
            .output()
            .map_err(LaneError::Unwritten)?;
        if ran.status.success() {
            return Ok(());
        }
        let said = String::from_utf8_lossy(&ran.stderr).trim().to_string();
        Err(LaneError::Unmade(said))
    }

    /// The main checkout's scratch folder, whose records every lane shares.
    pub(crate) fn scratch(&self) -> PathBuf {
        self.main.join(SCRATCH)
    }

    fn worktrees(&self) -> PathBuf {
        self.scratch().join(WORKTREES)
    }

    fn record(&self) -> PathBuf {
        self.scratch().join(OPEN_LANES)
    }
}

/// The main checkout of the repository a folder lies in: the folder above the outermost scratch folder's worktrees,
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

/// The names of what a folder holds, in order; none where the folder is not there.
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
        pub(super) const THIRD: &str = "lane3";
        pub(super) const FOURTH: &str = "lane4";
    }
    use test_names::{FIRST, FOURTH, SECOND, THIRD};

    /// The lanes a test's main checkout has worktrees for: one more than may be open.
    pub(crate) const LANES: [&str; MOST_OPEN + 1] = [FIRST, SECOND, THIRD, FOURTH];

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

        /// The main checkout.
        pub(crate) fn main(&self) -> &Path {
            &self.main
        }
    }
}

#[cfg(test)]
mod tests {
    use super::testing::{test_lanes, LANES};
    use super::*;
    use crate::shell_command::testing::{commit_once, run_git, test_repository};

    #[test]
    fn a_fourth_lane_is_refused_naming_the_three_that_are_open_until_one_closes() {
        let lanes = test_lanes("open-lanes-fourth");
        let [first, others @ .., fourth] = LANES;
        for lane in [first].into_iter().chain(others) {
            lanes.open(lane).expect("fewer than three are open");
        }
        lanes.open(first).expect("it is open already");
        let refused = lanes.open(fourth).expect_err("three are open");
        let said = refused.message(fourth);
        assert_eq!(said, "lane4 is not opened: at most 3 lanes are open, and lane, lane2, lane3 are; close one first");
        assert!(!lanes.is_open(fourth));
        lanes.close(first).expect("the lane closes");
        lanes.open(fourth).expect("one of the three closed");
        assert!(lanes.is_open(fourth) && !lanes.is_open(first));
        lanes.close(first).expect("a closed lane stays closed");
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
        let lanes = test_checkout("open-lanes-new-worktree");
        let [_, lane, ..] = LANES;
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
        let lanes = test_checkout("open-lanes-branch-there");
        let [_, lane, ..] = LANES;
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
    fn a_fourth_lane_is_refused_without_its_worktree_made() {
        let lanes = test_checkout("open-lanes-fourth-unmade");
        let [first, others @ .., fourth] = LANES;
        for lane in [first].into_iter().chain(others) {
            lanes.open(lane).expect("fewer than three are open");
        }
        let refused = lanes.open(fourth);
        let is_made = lanes.worktree(fourth).exists();
        fs::remove_dir_all(lanes.main()).expect("the checkout is removed");
        assert!(matches!(refused, Err(LaneError::TooMany(_))));
        assert!(!is_made);
    }

    #[test]
    fn a_lane_whose_worktree_git_cannot_make_is_refused_with_what_git_said() {
        let lanes = test_checkout("open-lanes-unmade");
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
        let lanes = test_lanes("open-lanes-not-a-name");
        for name in ["", "..", ".", "lane/src", "lane/"] {
            let refused = lanes.open(name).expect_err("it is not one folder's name");
            assert!(matches!(refused, LaneError::NotAName), "{name}");
        }
        assert!(lanes.open_names().is_empty());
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
