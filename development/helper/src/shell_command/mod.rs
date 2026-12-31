// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The hook that Claude Code runs before each shell command and each write of its editing tools
//! (`.claude/settings.json`): it reads the call as JSON on standard input, and answers with a denial where a rule
//! refuses it.

pub(crate) mod allowed_programs;
mod character_reader;
mod command_reader;
mod commit_form;
mod folder_change;
pub(crate) mod git_calls;
pub(crate) mod make_calls;
mod program_options;
pub(crate) mod program_starts;
pub(crate) mod program_uses;
mod python_script;
mod python_text;
pub(crate) mod shell_text;
#[cfg(test)]
mod tests;
mod throwaway_worktree;
mod tool_records;
mod written_files;

use std::env::current_exe;
use std::fs::canonicalize;
use std::io::Read;
use std::panic::catch_unwind;
use std::path::{Component, Path, PathBuf};
use std::process::ExitCode;

use llamatron_core::data::Data;
use llamatron_model::file::data::json::json;
use llamatron_model::file::data::loading::load;

use self::allowed_programs::unlisted_program;
use self::command_reader::StartedCommands;
use self::commit_form::misformed_commit;
use self::folder_change::left_open_lane;
use self::make_calls::{closed_lane, followed, set_for_make};
use self::tool_records::{changed_check_record, used_lane_record, written_record};
use self::written_files::{
    edited_in_place, printed_into, unlisted_path, unlisted_target, written_into,
};
use crate::constants::shell_command::{
    COMMAND, DECISION, DENY, EVENT, FOLDER, OUTPUT, PRE_TOOL_USE, REASON, SCRATCH, TOOL_INPUT,
    WORKTREES, WRITTEN_FILE,
};
use crate::constants::shell_text::{HOME, HOME_START};
use crate::work_lanes::WorkLanes;
use crate::workspace::{BUILD_OUTPUT, PROGRAM_SOURCE};

/// Answer the call on standard input. What cannot be read passes, and so does everything where the hook itself fails,
/// since a hook that refused every command would stop all work.
pub(crate) fn run(_arguments: &[String]) -> ExitCode {
    let mut asked = String::new();
    if std::io::stdin().read_to_string(&mut asked).is_err() {
        return ExitCode::SUCCESS;
    }
    let refused = catch_unwind(|| refused_call(&asked)).unwrap_or_default();
    if let Some(why) = refused {
        println!("{}", json(&denial(&why)));
    }
    ExitCode::SUCCESS
}

/// Why the call that Claude Code describes is refused.
fn refused_call(asked: &str) -> Option<String> {
    let asked = load(asked).ok()?;
    let given = |name: &str| asked.get(TOOL_INPUT)?.get(name)?.as_str();
    let named_folder = asked.get(FOLDER).and_then(Data::as_str).map(PathBuf::from);
    let folder = named_folder
        .or_else(|| std::env::current_dir().ok())
        .unwrap_or_default();
    let lanes = WorkLanes::of_this_build();
    match given(WRITTEN_FILE) {
        Some(file) => {
            written_record(file, &folder, &lanes).or_else(|| unlisted_path(file, &folder, &lanes))
        }
        None => refused_command(given(COMMAND)?, &folder, &lanes),
    }
}

/// Why a rule refuses a command, or none where it lets it pass.
type CommandRule = fn(&StartedCommands, &WorkLanes) -> Option<String>;

const RULES: [CommandRule; 12] = [
    misformed_commit,
    unlisted_program,
    set_for_make,
    followed,
    closed_lane,
    left_open_lane,
    used_lane_record,
    changed_check_record,
    printed_into,
    written_into,
    edited_in_place,
    unlisted_target,
];

fn refused_command(command: &str, folder: &Path, lanes: &WorkLanes) -> Option<String> {
    let started = StartedCommands::from_text(command, folder);
    RULES.iter().find_map(|rule| rule(&started, lanes))
}

fn denial(why: &str) -> Data {
    let output = Data::map_of(vec![
        (EVENT, Data::text(PRE_TOOL_USE)),
        (DECISION, Data::text(DENY)),
        (REASON, Data::text(why)),
    ]);
    Data::map_of(vec![(OUTPUT, output)])
}

/// A program's name without the path before it.
fn file_name(program: &str) -> &str {
    program.rsplit('/').next().unwrap_or(program)
}

/// Whether a path lies inside a copy of the repository whose top folder is given, outside that copy's scratch folder.
pub(crate) fn is_in_copy(path: &Path, top: &Path) -> bool {
    let Ok(in_scratch) = path.strip_prefix(top.join(SCRATCH)) else {
        return path.starts_with(top);
    };
    let mut parts = in_scratch.components().map(|part| part.as_os_str());
    parts.next() == Some(WORKTREES.as_ref())
        && parts.next().is_some()
        && parts.next().is_some_and(|part| part != SCRATCH)
}

/// A path as the command means it: the home folder for `~/`, the command's folder for a relative path, with `.` and
/// `..` worked out.
pub(crate) fn resolved(target: &str, folder: &Path) -> PathBuf {
    let home = std::env::var(HOME).unwrap_or_default();
    let expanded = match target.strip_prefix(HOME_START) {
        Some(rest) => Path::new(&home).join(rest),
        None => PathBuf::from(target),
    };
    let joined = if expanded.is_absolute() {
        expanded
    } else {
        folder.join(expanded)
    };
    let mut path = PathBuf::new();
    for part in joined.components() {
        match part {
            Component::ParentDir => {
                path.pop();
            }
            Component::CurDir => {}
            other => path.push(other),
        }
    }
    path
}

/// The top folder of the copy of the repository whose build folder this program is in, wherever it was built.
pub(crate) fn repository() -> PathBuf {
    let program = current_exe().and_then(canonicalize).unwrap_or_default();
    let build_output = Path::new(PROGRAM_SOURCE).join(BUILD_OUTPUT);
    let own_build = program
        .ancestors()
        .find(|folder| folder.ends_with(&build_output));
    let top = own_build.and_then(Path::parent).and_then(Path::parent);
    top.map(Path::to_path_buf).unwrap_or_default()
}

#[cfg(test)]
pub(crate) mod testing {
    use super::*;
    use crate::constants::worktrees::MAIN_BRANCH;
    use crate::program_output::git;

    /// The folder that the tests write in, each in a folder with a name of its own.
    pub(crate) fn tests_folder() -> PathBuf {
        repository().join("scratch/tests")
    }

    /// A repository the test makes anew, under a folder name of its own, its first branch main.
    pub(crate) fn test_repository(name: &str) -> PathBuf {
        let folder = tests_folder().join(name);
        if folder.exists() {
            std::fs::remove_dir_all(&folder).expect("the last run's repository is removed");
        }
        std::fs::create_dir_all(&folder).expect("the repository's folder is made");
        let init = ["init", "-q", "-b", MAIN_BRANCH];
        run_git(&folder, &init);
        folder
    }

    /// Make an empty commit on the branch a folder's repository is on.
    pub(crate) fn commit_once(folder: &Path) {
        let identity = ["-c", "user.name=test", "-c", "user.email=test"];
        let first_commit = ["commit", "-q", "--allow-empty", "-m", "start"];
        run_git(folder, &[&identity[..], &first_commit].concat());
    }

    /// Run git in a folder, the test failing where it fails; what it prints.
    pub(crate) fn run_git(folder: &Path, arguments: &[&str]) -> String {
        git(folder, arguments).expect("git succeeds")
    }
}
