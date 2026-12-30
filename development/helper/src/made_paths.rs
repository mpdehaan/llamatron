// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The paths of what the tools make in a copy of the repository and of what Claude writes there, each with its kind, as
//! development/made_paths.tsv lists them.

use std::path::Path;

use crate::constants::made_paths::{BETWEEN_PARTS, COMMENT, KIND, PATH};

const LIST: &str = include_str!("../../made_paths.tsv");

/// A line of the list: a path, from the top folder of a copy of the repository, and its kind.
struct MadePath {
    path: &'static str,
    kind: &'static str,
}

/// The paths of the kinds asked for, from the top folder of a copy of the repository, in the list's order.
pub(crate) fn paths_where(is_asked: impl Fn(&str) -> bool) -> Vec<&'static str> {
    let asked = listed().filter(|made| is_asked(made.kind));
    asked.map(|made| made.path).collect()
}

/// Whether the list has a path, written from the top folder of a copy of the repository.
pub(crate) fn is_listed(path: &Path) -> bool {
    listed().any(|made| path == Path::new(made.path))
}

fn listed() -> impl Iterator<Item = MadePath> {
    let lines = LIST.lines().filter(|line| !line.starts_with(COMMENT));
    lines.filter_map(|line| {
        let parts: Vec<&str> = line.split(BETWEEN_PARTS).collect();
        Some(MadePath {
            path: parts.get(PATH)?,
            kind: parts.get(KIND)?,
        })
    })
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::process::Command;

    use super::*;
    use crate::constants::shell_command::SHELL;
    use crate::constants::worktrees::{ADD, QUIET, WORKTREE};
    use crate::program_output::output_of;
    use crate::shell_command::repository;
    use crate::shell_command::testing::{commit_once, run_git, test_repository};

    /// What make clean runs, and the list it reads.
    const CLEAN: &str = "development/scripts/clean.sh";
    const LIST_FILE: &str = "development/made_paths.tsv";
    /// The lane's worktree.
    const LANE: &str = "scratch/worktrees/lane";
    /// Files that can be made again, in the main checkout and in the lane, and files that cannot.
    const MADE: [&str; 6] = [
        "src/target/release/llamatron",
        "scratch/records/of_main",
        "scratch/run/notes.txt",
        "docs/screenshots/arrange.png",
        "scratch/worktrees/lane/src/target/release/llamatron",
        "scratch/worktrees/lane/scratch/run/notes.txt",
    ];
    const LEFT: [&str; 8] = [
        "scratch/worktrees/lane/.git",
        "src/not_committed.rs",
        "scratch/sounds/bass.wav",
        "scratch/trials/one/Cargo.toml",
        "output/previews/bass.wav",
        "scratch/worktrees/lane/src/not_committed.rs",
        "scratch/worktrees/lane/scratch/reviews/plan.md",
        "scratch/worktrees/lane2/src/target/release/llamatron",
    ];

    /// Those of some files that are in a repository.
    fn there(main: &Path, files: &[&'static str]) -> Vec<&'static str> {
        let is_there = |file: &&&str| main.join(file).exists();
        files.iter().filter(is_there).copied().collect()
    }

    #[test]
    fn make_clean_deletes_what_can_be_made_again_and_nothing_else() {
        let main = test_repository("make-clean");
        commit_once(&main);
        run_git(&main, &[WORKTREE, ADD, QUIET, LANE]);
        let copied = [CLEAN, LIST_FILE];
        let written = MADE.iter().chain(&LEFT[1..]).chain(&copied);
        for file in written.map(|file| main.join(file)) {
            let folder = file.parent().expect("the file is in a folder");
            fs::create_dir_all(folder).expect("the folder is made");
            fs::write(file, LIST).expect("the file is written");
        }
        fs::copy(repository().join(CLEAN), main.join(CLEAN)).expect("the script is copied");
        output_of(Command::new(SHELL).arg(main.join(CLEAN))).expect("make clean ends");
        assert_eq!(there(&main, &MADE), Vec::<&str>::new());
        assert_eq!(there(&main, &LEFT), LEFT);
    }
}
