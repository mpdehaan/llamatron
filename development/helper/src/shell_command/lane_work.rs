// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Work that fills the computer's cores (a build, a test, a check, a comparison, a landing), which the hook refuses
//! where it is started from the worktree of a lane that is not open.

use std::path::{Path, PathBuf};

use llamatron_strings::named;
use llamatron_strings::text::fill;

use super::scripts::script_lines;
use super::{
    command_folder, commands_in_folders, file_name, letters_of, program_and_arguments, resolved,
    without_heredoc_bodies,
};
use crate::constants::lane_work::{
    COMMAND_OPTION, ENDS_GROUP, LANE_WORK, LEADING_WORDS, LINE_JOIN, SHELLS, VALUE_OPTION,
};
use crate::constants::shell_command::{INTERPRETERS, OPTION_START, WORD_AND_NEXT};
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
    let mut found = FoundWork::new(lanes);
    found.read_line(command, folder);
    let lane = found
        .folders
        .iter()
        .filter_map(|folder| lanes.lane_of(folder))
        .find(|lane| !lanes.is_open(lane))?;
    Some(named(MSG_LANE_NOT_OPEN, &[(fill::NAME, lane.into())]))
}

/// The folders in which a command starts such work, found by reading the command, the line it hands to a shell, and
/// each script of a scratch folder it runs, once.
struct FoundWork<'lanes> {
    lanes: &'lanes WorkLanes,
    scripts: Vec<PathBuf>,
    folders: Vec<PathBuf>,
}

impl<'lanes> FoundWork<'lanes> {
    fn new(lanes: &'lanes WorkLanes) -> Self {
        Self {
            lanes,
            scripts: Vec::new(),
            folders: Vec::new(),
        }
    }

    /// Read each command of a line run from a folder, a line ending in a backslash going on in the next.
    fn read_line(&mut self, line: &str, folder: &Path) {
        let line = without_heredoc_bodies(&line.replace(LINE_JOIN, " "));
        for command in commands_in_folders(&line, folder) {
            self.read_command(&command.words, &command.folder);
        }
    }

    /// Read one command's words: such work itself, a script, or what starts another command, such as `sh`, `time` or
    /// the `do` of a loop, with its options.
    fn read_command(&mut self, words: &[String], folder: &Path) {
        let Some((program, arguments)) = program_and_arguments(words) else {
            return;
        };
        let program = program.trim_end_matches(ENDS_GROUP);
        let name = file_name(program);
        if starts_another(name) {
            let (options, rest) = arguments.split_at(option_count(arguments));
            let has_line = SHELLS.contains(&name) && options.iter().any(|word| hands_a_line(word));
            match rest.first() {
                Some(line) if has_line => self.read_line(line, folder),
                _ => self.read_command(rest, folder),
            }
        } else if LANE_WORK
            .iter()
            .any(|work| work.is_started_by(name, arguments))
        {
            self.folders.push(command_folder(words, folder));
        } else {
            self.read_script(&resolved(program, folder), folder);
        }
    }

    /// Read a script run from a folder, where it is a file of a scratch folder that was not read yet.
    fn read_script(&mut self, script: &Path, folder: &Path) {
        if !self.lanes.is_in_scratch(script) || self.scripts.iter().any(|read| read == script) {
            return;
        }
        let Ok(text) = std::fs::read_to_string(script) else {
            return;
        };
        self.scripts.push(script.to_path_buf());
        for line in script_lines(script, &text) {
            self.read_line(&line, folder);
        }
    }
}

/// Whether a program starts the command, or runs the script, handed to it.
fn starts_another(name: &str) -> bool {
    [&LEADING_WORDS[..], &SHELLS, &INTERPRETERS]
        .iter()
        .any(|names| names.contains(&name))
}

/// How many of a program's arguments are its options, each with its value where it takes one.
fn option_count(arguments: &[String]) -> usize {
    match arguments {
        [option, _, rest @ ..] if letters_of(option).ends_with(VALUE_OPTION) => {
            WORD_AND_NEXT + option_count(rest)
        }
        [option, rest @ ..] if option.starts_with(OPTION_START) => 1 + option_count(rest),
        _ => 0,
    }
}

/// Whether an option hands a shell a command line, not a script: `-c`, or a group of letters holding it, such as
/// `-lc`.
fn hands_a_line(option: &str) -> bool {
    letters_of(option).contains(COMMAND_OPTION)
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::*;
    use crate::constants::lane_work::PYTHON_ENDING;
    use crate::constants::shell_command::SHELL;
    use crate::open_lanes::testing::{test_lanes, LANES};

    /// Commands that build, test, check, compare or land, each as a run types it.
    const WORK: [&str; 29] = [
        "make -f Makefile.dev \"check\"",
        "'cargo' 'build' --release",
        "make -f Makefile.dev \\\n    check",
        "sh -c \"make -f Makefile.dev check\"",
        "bash -lc 'cd src && cargo build'",
        "bash -eo pipefail -c 'cargo test | tail -5'",
        "nohup sh -c \"sleep 5; sh -c 'cargo test'\" &",
        "(cd src && sh -c 'cargo build')",
        "cargo build --release",
        "PATH=\"$HOME/.cargo/bin:$PATH\" cargo +stable test -p llamatron-model",
        "cargo nextest run --workspace 2>&1 | tail -5",
        "cargo run -p llamatron-helper",
        "cargo clippy --workspace",
        "make -f Makefile.dev check",
        "CARGO_BUILD_JOBS=5 make -f Makefile.dev land",
        "make -f Makefile.dev compare STEP=render",
        "make -f Makefile.dev compare-render",
        "make -f Makefile.dev test-page",
        "make build",
        "sh build.sh",
        "./build.sh > scratch/build.log 2>&1",
        "src/target/commit-check/llamatron-helper run land --without-landing",
        "src/target/commit-check/llamatron-helper run test_page",
        "src/target/release/llamatron-helper compare-render",
        "src/target/release/llamatron-helper record-window scratch/records/lane/branch",
        "time cargo build",
        "for step in load save; do cargo test $step; done",
        "(cd src && cargo build)",
        "git log --oneline; cargo test",
    ];
    /// Commands that read, write or commit.
    const OTHER_WORK: [&str; 16] = [
        "sh -c 'git log --oneline -5'",
        "sh -c \"grep -rn 'cargo build' development\"",
        "sh -n build.txt -c 'cargo build'",
        "git log --oneline -5",
        "grep -rn \"cargo build\" development",
        "cat development/scripts/dead_code.sh build.sh",
        "src/target/commit-check/llamatron-helper explain land",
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

    /// Scripts of a lane's scratch folder that build or test, each by its name and its text; the last two start the
    /// first, and themselves again.
    const WORK_SCRIPTS: [(&str, &str); 6] = [
        ("scratch/scripts/build.sh.txt", "#!/bin/sh\n# It's a build.\ncd src\ncargo build\n"),
        ("scratch/scripts/loop.sh", "for step in load save; do\n    cargo test \\\n        $step\ndone\n"),
        ("scratch/list.py", "import subprocess\ncommand = [\n    \"cargo\", \"check\",\n    \"--workspace\",\n]\n"),
        ("scratch/line.py", "# It's a check.\nos.system(f\"make -f Makefile.dev check {step}\")\n"),
        ("scratch/again.sh", "sh scratch/again.sh\nsh scratch/scripts/build.sh.txt\n"),
        ("scratch/again.py", "run([\"python3\", \"scratch/again.py\"])\nrun([\"sh\", \"scratch/scripts/build.sh.txt\"])\n"),
    ];
    /// Scripts that only read, write or speak of a build, and one outside the scratch folder.
    const OTHER_SCRIPTS: [(&str, &str); 4] = [
        (
            "scratch/read.sh",
            "# Usage: sh build.sh; cargo build\ngit log\ncat <<'EOF'\ncargo build\nEOF\n",
        ),
        (
            "scratch/edit.py",
            "text = text.replace(\"cargo build\", \"cargo test\")\nprint(\"make check failed\")\n",
        ),
        (
            "scratch/show.py",
            "subprocess.run([\"git\", \"log\", \"--grep\", \"cargo build\"])\n",
        ),
        ("development/scripts/other.sh", "cargo build\n"),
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

    /// The hook's answers to a script, by its name and its text, written into a lane's worktree and started from there
    /// in every way a run starts one.
    fn answers(
        lanes: &WorkLanes,
        lane: &str,
        (name, text): &(&str, &str),
    ) -> BTreeSet<Option<String>> {
        let worktree = lanes.worktree(lane);
        let path = worktree.join(name);
        let folder = path.parent().expect("a folder holds the script");
        std::fs::create_dir_all(folder).expect("the script's folder is made");
        std::fs::write(&path, text).expect("the script is written");
        let runner = if name.ends_with(PYTHON_ENDING) {
            ".venv/bin/python -u"
        } else {
            SHELL
        };
        let commands = [
            format!("{runner} {name} --apply"),
            (*name).to_string(),
            format!("sh -c '{runner} {name}' > scratch/out.log"),
            format!("cd {} && {runner} {name}", worktree.display()),
        ];
        let answer = |command: &String| closed_lane(command, &worktree, lanes);
        commands.iter().map(answer).collect()
    }

    #[test]
    fn a_script_in_scratch_that_starts_such_work_is_refused_from_a_lane_that_is_not_open() {
        let lanes = test_lanes("lane-work-scripts");
        let [open, closed, ..] = LANES;
        lanes.open(open).expect("the lane opens");
        let passed = BTreeSet::from([None]);
        for script in &WORK_SCRIPTS {
            let refused = BTreeSet::from([refused_for(closed)]);
            assert_eq!(answers(&lanes, closed, script), refused, "{script:?}");
            assert_eq!(answers(&lanes, open, script), passed, "{script:?}");
        }
        for script in &OTHER_SCRIPTS {
            assert_eq!(answers(&lanes, closed, script), passed, "{script:?}");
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
            format!("{elsewhere}/src/target/commit-check/llamatron-helper -C {elsewhere} record-window scratch/records/branch"),
        ] {
            let refused = closed_lane(&command, &lanes.worktree(open), &lanes);
            assert_eq!(refused, refused_for(closed), "{command}");
        }
    }
}
