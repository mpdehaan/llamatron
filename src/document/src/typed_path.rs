// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The file or the folder that a text typed in the dialog that asks for a file names: a name in the folder shown, a
//! path from it, or a whole path from the home folder or the computer's first folder.

use std::path::{Component, Path, PathBuf};

use llamatron_model::file::file_job::{FileJob, FileUse, ListedFiles};
use llamatron_strings::named;
use llamatron_strings::text::{files, fill};

use crate::saving::HOME;

/// The mark that stands for the home folder at the start of a typed path.
const HOME_MARK: char = '~';
/// What parts the folders of a path, and ends one that names a folder.
const FOLDER_MARK: char = '/';

/// What a typed text names: a folder to show, or a file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TypedPath {
    Folder(PathBuf),
    File(PathBuf),
}

impl TypedPath {
    /// What a text names, typed for a job in a folder, a file given the job's extension where it has none of its own;
    /// none for a text of nothing but blanks.
    pub fn new(typed: &str, folder: &Path, job: &FileJob) -> Option<TypedPath> {
        let typed = typed.trim();
        if typed.is_empty() {
            return None;
        }
        let path = without_steps_up(&folder.join(expand_home(typed)));
        let ListedFiles::OfKind(kind) = job.listed else {
            return Some(TypedPath::Folder(path));
        };
        if typed.ends_with(FOLDER_MARK) || path.is_dir() {
            return Some(TypedPath::Folder(path));
        }
        let name = path.file_name().map(|name| name.to_string_lossy().to_string())?;
        let is_whole = kind.is_name_of(&name) || (job.usage == FileUse::Reads && path.exists());
        if is_whole {
            return Some(TypedPath::File(path));
        }
        let extension = kind.extensions.first().copied().unwrap_or_default();
        let ending = named(files::MSG_FILE_ENDING, &[(fill::NAME, extension.into())]);
        Some(TypedPath::File(path.with_file_name(format!("{name}{ending}"))))
    }
}

/// A typed path with the home mark at its start read as the home folder.
fn expand_home(typed: &str) -> String {
    match (typed.strip_prefix(HOME_MARK), std::env::var(HOME)) {
        (Some(rest), Ok(home)) if rest.is_empty() || rest.starts_with(FOLDER_MARK) => {
            format!("{home}{rest}")
        }
        _ => typed.to_string(),
    }
}

/// A path with each step up to the folder above taken, so that it names each folder once.
fn without_steps_up(path: &Path) -> PathBuf {
    let mut taken = PathBuf::new();
    for part in path.components() {
        match part {
            Component::CurDir => {}
            Component::ParentDir => {
                taken.pop();
            }
            other => taken.push(other),
        }
    }
    taken
}

#[cfg(test)]
mod tests {
    use llamatron_model::file::file_job::SAVE_SET;

    use super::TypedPath;

    /// A typed name is given the set's extension where it has none, and either extension it has stays; blanks name
    /// nothing.
    #[test]
    fn a_typed_name_saves_to_a_set_file_of_that_name() {
        let folder = std::env::temp_dir();
        let named = |typed: &str| TypedPath::new(typed, &folder, &SAVE_SET);
        let file = |name: &str| Some(TypedPath::File(folder.join(name)));
        assert_eq!(named(" song "), file("song.yml"));
        assert_eq!(named("song.YAML"), file("song.YAML"));
        assert_eq!(named("   "), None);
    }
}
