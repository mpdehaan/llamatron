// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A folder of the computer as the dialog that asks for a file lists it: the folder above it, its folders, its files of
//! one kind, and how many others it contains; and a new folder made in it.

use std::fs::Metadata;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use llamatron_core::editing::refused::Refused;
use llamatron_model::file::file_job::ListedFiles;
use llamatron_strings::named;
use llamatron_strings::text::{files, fill};

/// What the names of the files and folders that the system hides start with.
const HIDDEN_MARK: char = '.';

/// A folder: its path, its rows in the order shown, and how many files it contains that no row shows. The files and
/// folders that the system hides are neither shown nor counted.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Folder {
    path: PathBuf,
    rows: Vec<FolderRow>,
    files_not_shown: usize,
}

/// A row of a folder: the folder above it, a folder in it, or a file in it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FolderRow {
    Above,
    Folder(FolderEntry),
    File(FolderEntry),
}

/// A file or a folder in a folder: its name, when it was changed, none where the system does not say, and its size in
/// bytes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FolderEntry {
    pub name: String,
    pub changed: Option<SystemTime>,
    pub bytes: u64,
}

impl FolderEntry {
    fn new(name: String, facts: &Metadata) -> FolderEntry {
        FolderEntry { name, changed: facts.modified().ok(), bytes: facts.len() }
    }

    /// The entry's place in a list by name, the case of the letters ignored.
    fn sort_key(&self) -> (String, String) {
        (self.name.to_lowercase(), self.name.clone())
    }
}

impl Folder {
    /// The folder at a path, with the files listed as rows; refused where the system does not let it be read.
    pub fn read(path: PathBuf, listed: ListedFiles) -> Result<Folder, Refused> {
        let entries = std::fs::read_dir(&path)
            .map_err(|error| refused_at(files::ERR_FOLDER_NOT_READ, &path, &error))?;
        let (mut folders, mut shown, mut files_not_shown) = (Vec::new(), Vec::new(), 0);
        for entry in entries.filter_map(Result::ok) {
            let name = entry.file_name().to_string_lossy().to_string();
            // The facts of what a link leads to; a link that leads nowhere has none.
            let Ok(facts) = std::fs::metadata(entry.path()) else { continue };
            if name.starts_with(HIDDEN_MARK) {
                continue;
            }
            if facts.is_dir() {
                folders.push(FolderEntry::new(name, &facts));
            } else if is_listed(listed, &name) {
                shown.push(FolderEntry::new(name, &facts));
            } else {
                files_not_shown += 1;
            }
        }
        folders.sort_by_cached_key(FolderEntry::sort_key);
        shown.sort_by_cached_key(FolderEntry::sort_key);
        let above = path.parent().map(|_| FolderRow::Above);
        let folders = folders.into_iter().map(FolderRow::Folder);
        let rows = above.into_iter().chain(folders).chain(shown.into_iter().map(FolderRow::File));
        Ok(Folder { rows: rows.collect(), path, files_not_shown })
    }

    /// The folder's path.
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// The rows, in the order shown: the folder above, the folders, then the files, each by name.
    pub fn rows(&self) -> &[FolderRow] {
        &self.rows
    }

    /// Whether a row shows a file.
    pub fn has_files(&self) -> bool {
        self.rows.iter().any(|row| matches!(row, FolderRow::File(_)))
    }

    /// How many files it contains that no row shows.
    pub fn files_not_shown(&self) -> usize {
        self.files_not_shown
    }

    /// The path a row leads to.
    pub fn row_path(&self, row: &FolderRow) -> PathBuf {
        match row {
            FolderRow::Above => self.path.parent().unwrap_or(&self.path).to_path_buf(),
            FolderRow::Folder(entry) | FolderRow::File(entry) => self.path.join(&entry.name),
        }
    }
}

/// Whether a file of a name is one a list shows.
fn is_listed(listed: ListedFiles, name: &str) -> bool {
    match listed {
        ListedFiles::OfKind(kind) => kind.is_name_of(name),
        ListedFiles::None => false,
    }
}

/// Make a folder at a path; refused where the system does not let it be made.
pub fn make_folder(path: &Path) -> Result<(), Refused> {
    std::fs::create_dir(path).map_err(|error| refused_at(files::ERR_FOLDER_NOT_MADE, path, &error))
}

/// A refusal of a folder, by its path and as the system says it.
fn refused_at(text: &str, path: &Path, error: &std::io::Error) -> Refused {
    let words =
        [(fill::PATH, path.display().to_string().into()), (fill::ERROR, error.to_string().into())];
    Refused::said(named(text, &words))
}
