// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Work that fills the computer's cores (a build, a test, a check, a comparison, a landing), which the hook refuses
//! where it is started from the worktree of a lane that is not open.

use std::path::Path;

use llamatron_strings::named;
use llamatron_strings::text::fill;

use super::{command_folder, commands_in_folders, program_and_arguments, without_heredoc_bodies};
use crate::constants::lane_work::{ENDS_GROUP, LANE_WORK, LEADING_WORDS};
use crate::constants::shell_command::OPTION_START;
use crate::open_lanes::WorkLanes;
use crate::subcommands::Subcommand;
use crate::text::MSG_LANE_NOT_OPEN;

/// A program that builds, tests, checks, compares or lands: always, or where one of its arguments says so.
pub(crate) struct LaneWork {
    program: &'static str,
    when: DoneWhen,
}

/// When a program does such work: whatever it is given, where an argument starts with one of some words, or where an
/// argument is one of this tool's subcommands that run the program.
pub(crate) enum DoneWhen {
    Always,
    Given(&'static [&'static str]),
    RunsProgram,
}

impl LaneWork {
    pub(crate) const fn new(program: &'static str, when: DoneWhen) -> LaneWork {
        LaneWork { program, when }
    }

    /// Whether a program, by its name without its path, does such work with its arguments.
    fn is_started_by(&self, program: &str, arguments: &[String]) -> bool {
        program == self.program
            && match self.when {
                DoneWhen::Always => true,
                DoneWhen::Given(words) => arguments
                    .iter()
                    .any(|argument| words.iter().any(|word| argument.starts_with(word))),
                DoneWhen::RunsProgram => arguments
                    .iter()
                    .filter_map(|argument| Subcommand::named(argument))
                    .any(Subcommand::runs_program),
            }
    }
}

/// Why a command run from a folder is refused as work from a lane that is not open; None from an open lane, from the
/// main checkout, and for a command that only reads or writes.
pub(super) fn closed_lane(command: &str, folder: &Path, lanes: &WorkLanes) -> Option<String> {
    let line = without_heredoc_bodies(command);
    let lane = commands_in_folders(&line, folder)
        .into_iter()
        .filter(|command| is_lane_work(&command.words))
        .filter_map(|command| lanes.lane_of(&command_folder(&command.words, &command.folder)))
        .find(|lane| !lanes.is_open(lane))?;
    Some(named(MSG_LANE_NOT_OPEN, &[(fill::NAME, lane.into())]))
}

/// Whether one command's words start such work, themselves or through what starts another command, such as `sh`,
/// `time` or the `do` of a loop, with its options.
fn is_lane_work(words: &[String]) -> bool {
    let Some((program, arguments)) = program_and_arguments(words) else {
        return false;
    };
    let name = file_name(program);
    if LEADING_WORDS.contains(&name) {
        let options = arguments
            .iter()
            .take_while(|word| word.starts_with(OPTION_START));
        return is_lane_work(&arguments[options.count()..]);
    }
    LANE_WORK
        .iter()
        .any(|work| work.is_started_by(name, arguments))
}

/// A program's name without the path before it, or the `)` of the group it ends.
fn file_name(program: &str) -> &str {
    let name = program.rsplit('/').next().unwrap_or(program);
    name.trim_end_matches(ENDS_GROUP)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::open_lanes::testing::{test_lanes, LANES};

    /// Commands that build, test, check, compare or land, each as a run types it.
    const WORK: [&str; 21] = [
        "cargo build --release",
        "PATH=\"$HOME/.cargo/bin:$PATH\" cargo +stable test -p llamatron-model",
        "cargo nextest run --workspace 2>&1 | tail -5",
        "cargo run -p llamatron-helper",
        "cargo clippy --workspace",
        "make -f Makefile.dev check",
        "CARGO_BUILD_JOBS=5 make -f Makefile.dev land",
        "make -f Makefile.dev compare STEP=render",
        "make -f Makefile.dev compare-render",
        "make -f Makefile.dev test-main-paths",
        "make build",
        "sh build.sh",
        "./build.sh > scratch/build.log 2>&1",
        "development/scripts/check_before_commit.sh --everything",
        "sh development/scripts/land.sh",
        "src/target/release/llamatron-helper compare-render",
        "src/target/release/llamatron-helper record-window scratch/records/lane/branch",
        "time cargo build",
        "for step in load save; do cargo test $step; done",
        "(cd src && cargo build)",
        "git log --oneline; cargo test",
    ];
    /// Commands that read, write or commit.
    const OTHER_WORK: [&str; 12] = [
        "git log --oneline -5",
        "grep -rn \"cargo build\" development",
        "cat development/scripts/land.sh build.sh",
        "git add src/lib.rs",
        "make -f Makefile.dev",
        "cargo fmt --manifest-path src/Cargo.toml --all",
        "src/target/release/llamatron-helper check-stale-build",
        "src/target/release/llamatron-helper compare-records scratch/a scratch/b",
        "src/target/release/llamatron-helper close-lane lane",
        "development/scripts/commit.sh src/lib.rs <<'M'\ncargo build\nM",
        "cat <<'EOF'\ncargo build\nEOF",
        "ls -la scratch",
    ];

    /// Why a command run from a folder is refused, the lane given named; None where it is let through.
    fn refused_for(lane: &str) -> Option<String> {
        Some(named(MSG_LANE_NOT_OPEN, &[(fill::NAME, lane.into())]))
    }

    #[test]
    fn work_from_a_lane_that_is_not_open_is_refused_and_from_an_open_one_passes() {
        let lanes = test_lanes("lane-work-open");
        let [open, closed, ..] = LANES;
        lanes.open(open).expect("the lane opens");
        for command in WORK {
            let from = |lane: &str| closed_lane(command, &lanes.worktree(lane), &lanes);
            assert_eq!(from(open), None, "{command}");
            assert_eq!(from(closed), refused_for(closed), "{command}");
            assert_eq!(
                closed_lane(command, lanes.main(), &lanes),
                None,
                "{command}"
            );
        }
        lanes.close(open).expect("the lane closes");
        assert_eq!(
            closed_lane(WORK[0], &lanes.worktree(open), &lanes),
            refused_for(open)
        );
    }

    #[test]
    fn a_read_or_a_commit_from_a_lane_that_is_not_open_passes() {
        let lanes = test_lanes("lane-work-reads");
        let [closed, ..] = LANES;
        for command in OTHER_WORK {
            assert_eq!(
                closed_lane(command, &lanes.worktree(closed), &lanes),
                None,
                "{command}"
            );
        }
    }

    /// The folder that counts is the one the command runs in: after a `cd`, by an option that names it, or in a
    /// worktree that stands in the lane's own.
    #[test]
    fn work_belongs_to_the_lane_of_the_folder_it_runs_in() {
        let lanes = test_lanes("lane-work-folders");
        let [open, closed, ..] = LANES;
        lanes.open(open).expect("the lane opens");
        let inside = lanes.worktree(open).join("scratch/worktrees/before");
        assert_eq!(closed_lane(WORK[0], &inside, &lanes), None);
        let elsewhere = lanes.worktree(closed).display().to_string();
        for command in [
            format!("cd {elsewhere} && cargo build"),
            format!("make -C {elsewhere} -f Makefile.dev check"),
        ] {
            let refused = closed_lane(&command, &lanes.worktree(open), &lanes);
            assert_eq!(refused, refused_for(closed), "{command}");
        }
    }
}
