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
use crate::writing::refuse_empty;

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
    /// written, where a song has nothing to export, or its earlier export is there and is not to be written over.
    pub fn write(&self) -> Result<Vec<String>, ExportError> {
        let mut document = Document::open(&self.set)?;
        let folder = self.folder.clone().unwrap_or_else(|| beside(&self.set));
        let songs: Vec<String> =
            document.setlist().song_names().into_iter().map(str::to_string).collect();
        for song in &songs {
            document.select_song(song);
            self.check_song(&document, &folder)?;
        }
        std::fs::create_dir_all(&folder)
            .map_err(|problem| ExportError::of_file(&folder, &problem))?;
        let mut lines = Vec::new();
        for song in songs {
            document.select_song(&song);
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

    /// Refuses the current song where it has nothing to export, or where its earlier export is in the folder and is not
    /// to be written over.
    fn check_song(&self, document: &Document, folder: &Path) -> Result<(), ExportError> {
        refuse_empty(document.song())?;
        match self.kind.existing(document, folder) {
            Some(existing) if !self.replace => {
                let path = existing.display().to_string();
                let words = [(fill::PATH, path.as_str().into())];
                Err(ExportError::new(named(cli::ERR_CLI_FILE_EXISTS, &words)))
            }
            _ => Ok(()),
        }
    }
}

/// The folder a set file stands in, the working folder for a set named with no folder.
fn beside(set: &Path) -> PathBuf {
    match set.parent() {
        Some(folder) if !folder.as_os_str().is_empty() => folder.to_path_buf(),
        _ => PathBuf::from("."),
    }
}
