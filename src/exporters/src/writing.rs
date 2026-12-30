// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! An export written: the open set's current song played into clips from a seed drawn afresh, which its sound also
//! takes, and written as a kind of export: the kind's one file at a path, or its several files into a folder, each
//! named from the set's file and the song; a file of the same name written over.

use std::path::{Path, PathBuf};

use llamatron_document::file_replacing::replace_file;
use llamatron_document::Document;
use llamatron_engine::realizer::{draw_seed, SongRealizer};
use llamatron_math::MersenneTwister;
use llamatron_model::objects::song::Song;
use llamatron_playback::export_progress::ExportProgress;
use llamatron_playback::offline::SongToRender;
use llamatron_strings::text::fill;
use llamatron_strings::{errors, named};

use crate::constants::export_kinds::ExportKind;
use crate::constants::name_templates::{ANY_PART, EXPORT_NAME};
use crate::error::ExportError;
use crate::file_names::safe_file_name;
use crate::midi::{song_file, stems, MidiExport, SongFileKind};
use crate::wav;

impl ExportKind {
    /// Write the current song's export of this kind to a target, its file or the folder of its files, and the path a
    /// person is shown for it, a kind that plays the song saying how far it has got; refused where the song has nothing
    /// to export, a file cannot be written, or a kind that plays the song is cancelled.
    pub fn write(
        self,
        document: &Document,
        target: &Path,
        progress: &ExportProgress,
    ) -> Result<PathBuf, ExportError> {
        let song = document.song();
        refuse_empty(song)?;
        let seed = draw_seed(&mut MersenneTwister::unseeded());
        let grid = SongRealizer::new(document.setlist(), song, Some(seed)).render()?;
        let name = export_name(document);
        let files: Vec<MidiExport> = match self {
            ExportKind::Stems => stems(&grid, &name)?,
            ExportKind::Multitrack => vec![song_file(&grid, &name, SongFileKind::Plain)?],
            ExportKind::GeneralMidi => vec![song_file(&grid, &name, SongFileKind::GeneralMidi)?],
            ExportKind::Wav => {
                wav::export(&SongToRender::new(document, &grid, seed), target, progress)?;
                Vec::new()
            }
        };
        for (file, bytes) in files {
            let path =
                if self.has_several_files() { target.join(file) } else { target.to_path_buf() };
            replace_file(&path, &bytes).map_err(|problem| ExportError::of_file(&path, &problem))?;
        }
        Ok(self.shown_path(document, target))
    }

    /// The target of the current song's export of this kind in a folder: its file by the name it is offered, or the
    /// folder itself for a kind of several files.
    pub fn target_in(self, document: &Document, folder: &Path) -> PathBuf {
        if self.has_several_files() {
            folder.to_path_buf()
        } else {
            folder.join(self.offered_name(document))
        }
    }

    /// The path a person is shown for the current song's export of this kind at a target: its file, or its files'
    /// pattern.
    fn shown_path(self, document: &Document, target: &Path) -> PathBuf {
        if self.has_several_files() {
            target.join(self.offered_name(document))
        } else {
            target.to_path_buf()
        }
    }

    /// The path a person is shown for the current song's export of this kind where one is at a target already; none
    /// where nothing of it is there.
    pub fn existing(self, document: &Document, target: &Path) -> Option<PathBuf> {
        let shown = self.shown_path(document, target);
        has_files_like(&shown).then_some(shown)
    }

    /// The name the current song's export of this kind is offered for its file, or its files' pattern.
    pub fn offered_name(self, document: &Document) -> String {
        named(self.files(), &[(fill::NAME, export_name(document).as_str().into())])
    }
}

/// Refuses a song with no track or no scene, which has nothing to export.
pub(crate) fn refuse_empty(song: &Song) -> Result<(), ExportError> {
    if song.track_names().is_empty() || song.scenes().is_empty() {
        return Err(ExportError::new(errors::ERR_NOTHING_TO_EXPORT.to_string()));
    }
    Ok(())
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

/// The name an export's files take: the set's file's name, or the one a set with no file is offered, and the song's,
/// made safe in a file's name.
fn export_name(document: &Document) -> String {
    let offered = document.offered_name();
    let set = Path::new(&offered).file_stem().map(|stem| stem.to_string_lossy().to_string());
    let set = set.unwrap_or_default();
    let words =
        [(fill::NAME, set.as_str().into()), (fill::SONG, document.current_song_name().into())];
    safe_file_name(&named(EXPORT_NAME, &words))
}
