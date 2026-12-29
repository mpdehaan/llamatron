// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The folders of the records of the window in the main checkout's scratch/records: one of main and one of the branch,
//! each named for the code it was made of, and the deletion of every record that a newer one replaces.

use std::path::{Path, PathBuf};
use std::{fmt, fs, io, process};

use crate::constants::records::{
    BROWSED, CHANGED, DESCRIPTIONS, HEAD, OF_BRANCH, OF_MAIN, PICTURES, RECORDED_FILES, RECORDS,
    SHORT_COMMIT, TESTS_LOG, TOURS_LOG, UNFINISHED,
};
use crate::constants::test_plan::FILES_NOT_COMMITTED;
use crate::constants::worktrees::IS_ON_MAIN;
use crate::program_output::{git, is_running};
use crate::records::file_names;
use crate::work_lanes::WorkLanes;

/// Everything a record contains.
const PARTS: [&str; 4] = [DESCRIPTIONS, PICTURES, TESTS_LOG, TOURS_LOG];
/// What is between the words of a record's name.
const BETWEEN_WORDS: char = '_';

/// The newest commit of a branch, or of the code in the folder, as a record's name says it.
pub(crate) fn newest_commit(folder: &Path, branch: &str) -> Result<String, String> {
    git(folder, &[&SHORT_COMMIT[..], &[branch]].concat())
}

/// Whether files in a folder that a record is made from have changes that are not committed.
fn has_changes(folder: &Path) -> Result<bool, String> {
    let status = [&FILES_NOT_COMMITTED[..], &RECORDED_FILES].concat();
    Ok(!git(folder, &status)?.is_empty())
}

/// What a record is of, which its folder's name says: a commit of main, a commit of the branch, a commit of the branch
/// with changes that were not committed, or a record that a process is making or left unfinished.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum RecordName {
    Main(String),
    Branch(String),
    ChangedBranch(String),
    Unfinished(String),
}

impl RecordName {
    /// The name of a record of the code that is in a folder now, which is of main where main contains its commit and none
    /// of the files that a record is made from has a change that is not committed.
    pub(crate) fn from_code(folder: &Path) -> Result<RecordName, String> {
        let commit = newest_commit(folder, HEAD)?;
        Ok(if has_changes(folder)? {
            RecordName::ChangedBranch(commit)
        } else if git(folder, &IS_ON_MAIN).is_ok() {
            RecordName::Main(commit)
        } else {
            RecordName::Branch(commit)
        })
    }

    /// What a folder's name says; none where it is no record's.
    fn from_folder_name(name: &str) -> Option<RecordName> {
        let words: Vec<&str> = name.split(BETWEEN_WORDS).collect();
        match words[..] {
            [OF_MAIN, commit] => Some(RecordName::Main(commit.to_string())),
            [OF_BRANCH, commit] => Some(RecordName::Branch(commit.to_string())),
            [OF_BRANCH, commit, CHANGED] => Some(RecordName::ChangedBranch(commit.to_string())),
            [UNFINISHED, process] => Some(RecordName::Unfinished(process.to_string())),
            _ => None,
        }
    }

    /// The name of a record that started with this name and whose code now has another: of code with changes, since its
    /// tests did not all read the same files. A record of main has none, since main never has such changes.
    pub(crate) fn once_made(self, now: &RecordName) -> Option<RecordName> {
        match self {
            same if same == *now => Some(same),
            RecordName::Branch(commit) | RecordName::ChangedBranch(commit) => {
                Some(RecordName::ChangedBranch(commit))
            }
            RecordName::Main(_) | RecordName::Unfinished(_) => None,
        }
    }

    fn is_of_main(&self) -> bool {
        matches!(self, RecordName::Main(_))
    }

    fn is_of_branch(&self) -> bool {
        matches!(self, RecordName::Branch(_) | RecordName::ChangedBranch(_))
    }
}

impl fmt::Display for RecordName {
    fn fmt(&self, text: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RecordName::Main(commit) => write!(text, "{OF_MAIN}{BETWEEN_WORDS}{commit}"),
            RecordName::Branch(commit) => write!(text, "{OF_BRANCH}{BETWEEN_WORDS}{commit}"),
            RecordName::ChangedBranch(commit) => {
                write!(
                    text,
                    "{OF_BRANCH}{BETWEEN_WORDS}{commit}{BETWEEN_WORDS}{CHANGED}"
                )
            }
            RecordName::Unfinished(process) => {
                write!(text, "{UNFINISHED}{BETWEEN_WORDS}{process}")
            }
        }
    }
}

/// The folder of the records.
pub(crate) struct RecordFolders {
    folder: PathBuf,
}

impl RecordFolders {
    pub(crate) fn new(main_checkout: &Path) -> RecordFolders {
        RecordFolders {
            folder: main_checkout.join(RECORDS),
        }
    }

    /// The records of the repository this program was built in, which every worktree shares.
    pub(crate) fn of_this_build() -> RecordFolders {
        RecordFolders::new(WorkLanes::of_this_build().main())
    }

    /// The whole record of main.
    pub(crate) fn of_main(&self) -> Option<PathBuf> {
        self.find(RecordName::is_of_main)
    }

    /// The whole record of the branch.
    pub(crate) fn of_branch(&self) -> Option<PathBuf> {
        self.find(RecordName::is_of_branch)
    }

    fn find(&self, is_wanted: fn(&RecordName) -> bool) -> Option<PathBuf> {
        file_names(&self.folder)
            .into_iter()
            .filter(|name| RecordName::from_folder_name(name).is_some_and(|name| is_wanted(&name)))
            .map(|name| self.folder.join(name))
            .find(|folder| is_record(folder))
    }

    /// Start a record in a folder of this process's own, once those that ended processes left unfinished are deleted.
    pub(crate) fn start(&self) -> io::Result<PathBuf> {
        self.delete_where(|name| name.is_some_and(is_left_unfinished))?;
        let name = RecordName::Unfinished(process::id().to_string());
        let folder = self.folder.join(name.to_string());
        delete_record(&folder)?;
        for part in [DESCRIPTIONS, PICTURES] {
            fs::create_dir_all(folder.join(part))?;
        }
        Ok(folder)
    }

    /// Give a whole record its name, and delete every record that it replaces: the others of main or of the branch,
    /// whichever it is of, those left unfinished, and those whose name says neither.
    pub(crate) fn finish(&self, record: &Path, name: &RecordName) -> io::Result<PathBuf> {
        let folder = self.folder.join(name.to_string());
        delete_record(&folder)?;
        fs::rename(record, &folder)?;
        self.delete_where(|other| match other {
            Some(other) if other == name => false,
            Some(other) if other.is_of_main() => name.is_of_main(),
            Some(other) if other.is_of_branch() => name.is_of_branch(),
            Some(other) => is_left_unfinished(other),
            None => true,
        })?;
        Ok(folder)
    }

    /// Make the branch's record main's where main is now the commit it was made of; the record of main's newest
    /// commit, where there is one.
    pub(crate) fn of_main_at(&self, commit: &str) -> io::Result<Option<PathBuf>> {
        let of_main = RecordName::Main(commit.to_string());
        let of_branch = RecordName::Branch(commit.to_string());
        let [main, branch] = [&of_main, &of_branch].map(|name| self.folder.join(name.to_string()));
        if is_record(&branch) {
            return self.finish(&branch, &of_main).map(Some);
        }
        Ok(is_record(&main).then_some(main))
    }

    /// Delete each record whose name, or the lack of one, is one of those to delete.
    fn delete_where(&self, is_deleted: impl Fn(Option<&RecordName>) -> bool) -> io::Result<()> {
        for name in file_names(&self.folder) {
            if is_deleted(RecordName::from_folder_name(&name).as_ref()) {
                delete_record(&self.folder.join(name))?;
            }
        }
        Ok(())
    }
}

/// Whether a record was left unfinished by a process that has ended.
fn is_left_unfinished(name: &RecordName) -> bool {
    matches!(name, RecordName::Unfinished(process) if !is_running(process))
}

/// Delete a folder that is a record; anything else stays.
pub(crate) fn delete_record(folder: &Path) -> io::Result<()> {
    if is_record(folder) {
        fs::remove_dir_all(folder)?;
    }
    Ok(())
}

/// Whether a path is a record: a folder, never a link to one, with a record's two folders and nothing that no record
/// contains.
fn is_record(path: &Path) -> bool {
    let is_folder = |path: &Path| fs::symlink_metadata(path).is_ok_and(|file| file.is_dir());
    let is_part = |name: &String| name == BROWSED || PARTS.contains(&name.as_str());
    is_folder(path)
        && [DESCRIPTIONS, PICTURES]
            .iter()
            .all(|part| is_folder(&path.join(part)))
        && file_names(path).iter().all(is_part)
}
