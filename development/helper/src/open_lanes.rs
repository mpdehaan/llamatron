// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The work lanes open for work on code, at most three at once: opening one and closing one, their record, an empty
//! file named for each in the main checkout's scratch folder, one place for every worktree, and the lane a folder
//! belongs to.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use llamatron_strings::named;
use llamatron_strings::text::fill;

use crate::constants::shell_command::{OPEN_LANES, SCRATCH, WORKTREES};
use crate::shell_command::is_in_copy;
use crate::text::{
    MSG_LANE_CLOSED, MSG_LANE_HAS_NO_WORKTREE, MSG_LANE_OPEN, MSG_NO_LANES, MSG_TOO_MANY_LANES,
};
use crate::MISUSED;

/// The most lanes open at once.
const MOST_OPEN: usize = 3;
/// The file git leaves at the top of each worktree.
const GIT_FILE: &str = ".git";
/// What stands between the names of a list.
const BETWEEN_NAMES: &str = ", ";

/// Open the lane named, where fewer than three are open or it is open already.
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
    NoWorktree,
    Unwritten(std::io::Error),
}

impl LaneError {
    /// What is said of the lane asked for.
    fn message(&self, lane: &str) -> String {
        match self {
            LaneError::TooMany(open) => lane_message(MSG_TOO_MANY_LANES, lane, open),
            LaneError::NoWorktree => lane_message(MSG_LANE_HAS_NO_WORKTREE, lane, &[]),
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

    /// Open a lane that has a worktree, where fewer than three are open; one that is open already stays open.
    pub(crate) fn open(&self, lane: &str) -> Result<(), LaneError> {
        if !self.has_worktree(lane) {
            return Err(LaneError::NoWorktree);
        }
        let open = self.open_names();
        if open.iter().any(|name| name == lane) {
            return Ok(());
        }
        if open.len() >= MOST_OPEN {
            return Err(LaneError::TooMany(open));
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

    fn worktrees(&self) -> PathBuf {
        self.main.join(SCRATCH).join(WORKTREES)
    }

    fn record(&self) -> PathBuf {
        self.main.join(SCRATCH).join(OPEN_LANES)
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
        pub(crate) const NOT_A_LANE: &str = "lane9";
    }
    pub(crate) use test_names::NOT_A_LANE;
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
    use super::testing::{test_lanes, LANES, NOT_A_LANE};
    use super::*;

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

    #[test]
    fn a_name_with_no_worktree_is_refused() {
        let lanes = test_lanes("open-lanes-no-worktree");
        for name in [NOT_A_LANE, "", "..", "lane/src"] {
            let refused = lanes.open(name).expect_err("it has no worktree");
            assert!(matches!(refused, LaneError::NoWorktree), "{name}");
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
