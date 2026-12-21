// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A set file exported without opening the window, as the command line's `--to` asks: every song of the set written as
//! a kind into a folder, beside the set unless one is named, an earlier export there written over only when told.

use std::path::{Path, PathBuf};

use llamatron_document::Document;
use llamatron_strings::named;
use llamatron_strings::text::{cli, fill};

use crate::constants::export_kinds::ExportKind;
use crate::error::ExportError;

/// The mark in a kind's files' pattern that stands for the part each of its files names differently.
const ANY_PART: char = '*';

/// An export of every song of a set file: the set, the kind, the folder named, none for the set's own, and whether an
/// earlier export there is written over.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SetExport {
    pub set: PathBuf,
    pub kind: ExportKind,
    pub folder: Option<PathBuf>,
    pub replace: bool,
}

impl SetExport {
    /// Export every song of the set, in the set's order, and the line saying where each went; refused, with nothing
    /// more written, at the first song whose earlier export is there and is not to be written over.
    pub fn write(&self) -> Result<Vec<String>, ExportError> {
        let mut document = Document::open(&self.set)?;
        let folder = self.folder.clone().unwrap_or_else(|| beside(&self.set));
        std::fs::create_dir_all(&folder)
            .map_err(|problem| ExportError::of_file(&folder, &problem))?;
        let songs: Vec<String> =
            document.setlist().song_names().into_iter().map(str::to_string).collect();
        let mut lines = Vec::new();
        for song in songs {
            document.select_song(&song);
            let shown = self.kind.shown_path(&document, &folder);
            if !self.replace && has_files_like(&shown) {
                let path = shown.display().to_string();
                let words = [(fill::PATH, path.as_str().into())];
                return Err(ExportError::new(named(cli::ERR_CLI_FILE_EXISTS, &words)));
            }
            let written = self.kind.write(&document, &folder)?.display().to_string();
            let words = [
                (fill::TARGET, self.kind.key().into()),
                (fill::SONG, song.as_str().into()),
                (fill::PATH, written.as_str().into()),
            ];
            lines.push(named(cli::MSG_CLI_WROTE, &words));
        }
        Ok(lines)
    }
}

/// The folder a set file stands in, the working folder for a set named with no folder.
fn beside(set: &Path) -> PathBuf {
    match set.parent() {
        Some(folder) if !folder.as_os_str().is_empty() => folder.to_path_buf(),
        _ => PathBuf::from("."),
    }
}

/// Whether a kind's file, or a file its files' pattern matches, is in its folder.
fn has_files_like(shown: &Path) -> bool {
    let (Some(folder), Some(pattern)) = (shown.parent(), shown.file_name()) else {
        return false;
    };
    let pattern = pattern.to_string_lossy();
    let Some((start, end)) = pattern.split_once(ANY_PART) else {
        return shown.exists();
    };
    let Ok(entries) = std::fs::read_dir(folder) else { return false };
    entries.filter_map(Result::ok).any(|entry| {
        let name = entry.file_name().to_string_lossy().to_string();
        name.starts_with(start) && name.ends_with(end)
    })
}
