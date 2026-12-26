// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! An export written: the open set's current song played into clips from a seed drawn afresh, which its sound also
//! takes, and written into a folder as a kind of export, its files named from the set's file and the song, a file of
//! the same name written over.

use std::path::{Path, PathBuf};

use llamatron_document::file_replacing::replace_file;
use llamatron_document::saving::save_as_offer;
use llamatron_document::Document;
use llamatron_engine::realizer::{draw_seed, SongRealizer};
use llamatron_math::MersenneTwister;
use llamatron_model::objects::instrument::Instrument;
use llamatron_model::objects::song::Song;
use llamatron_playback::export_progress::ExportProgress;
use llamatron_playback::offline::SongToRender;
use llamatron_strings::text::fill;
use llamatron_strings::{errors, named};

use crate::constants::export_kinds::ExportKind;
use crate::constants::name_templates::{ANY_PART, EXPORT_NAME};
use crate::error::ExportError;
use crate::file_names::safe_file_name;
use crate::live::{live_set, zipped, DEFAULT_TEMPLATE};
use crate::midi::{clip_tree, song_file, stems, MidiExport, SongFileKind};
use crate::wav;

impl ExportKind {
    /// Write the current song's export of this kind into a folder, and the path a person is shown for it: its file, or
    /// its files' pattern, a kind that plays the song saying how far it has got; refused where the song has nothing to
    /// export, a file cannot be written, or a kind that plays the song is cancelled.
    pub fn write(
        self,
        document: &Document,
        folder: &Path,
        progress: &ExportProgress,
    ) -> Result<PathBuf, ExportError> {
        let song = document.song();
        refuse_empty(song)?;
        let seed = draw_seed(&mut MersenneTwister::unseeded());
        let grid = SongRealizer::new(document.setlist(), song, Some(seed)).render()?;
        let name = export_name(document);
        let files: Vec<MidiExport> = match self {
            ExportKind::LiveSet => {
                refuse_plugin_tracks(song)?;
                let xml = live_set(&grid, DEFAULT_TEMPLATE)?;
                vec![(self.file_name(&name), zipped(&xml)?)]
            }
            ExportKind::Stems => stems(&grid, &name)?,
            ExportKind::Multitrack => vec![song_file(&grid, &name, SongFileKind::Plain)?],
            ExportKind::Clips => clip_tree(&grid, &name)?,
            ExportKind::GeneralMidi => vec![song_file(&grid, &name, SongFileKind::GeneralMidi)?],
            ExportKind::Wav => {
                let played = SongToRender::new(document, &grid, seed);
                wav::export(&played, &folder.join(self.file_name(&name)), progress)?;
                Vec::new()
            }
        };
        for (file, bytes) in files {
            let path = folder.join(file);
            replace_file(&path, &bytes).map_err(|problem| ExportError::of_file(&path, &problem))?;
        }
        Ok(self.shown_path(document, folder))
    }

    /// The path a person is shown for the current song's export of this kind in a folder: its file, or its files'
    /// pattern.
    fn shown_path(self, document: &Document, folder: &Path) -> PathBuf {
        folder.join(self.file_name(&export_name(document)))
    }

    /// The path a person is shown for the current song's export of this kind where one is in a folder already; none
    /// where nothing of it is there.
    pub fn existing(self, document: &Document, folder: &Path) -> Option<PathBuf> {
        let shown = self.shown_path(document, folder);
        has_files_like(&shown).then_some(shown)
    }

    /// The kind's file, or its files' pattern, for an export's name.
    fn file_name(self, name: &str) -> String {
        named(self.files(), &[(fill::NAME, name.into())])
    }
}

/// Refuses a song with no track or no scene, which has nothing to export.
pub(crate) fn refuse_empty(song: &Song) -> Result<(), ExportError> {
    if song.track_names().is_empty() || song.scenes().is_empty() {
        return Err(ExportError::new(errors::ERR_NOTHING_TO_EXPORT.to_string()));
    }
    Ok(())
}

/// Refuses a song with a track that plays through a plugin, whose sound a Live set does not have.
fn refuse_plugin_tracks(song: &Song) -> Result<(), ExportError> {
    let plays_a_plugin =
        |track| song.track_instrument(track).and_then(Instrument::played_plugin).is_some();
    if song.track_ids().into_iter().any(plays_a_plugin) {
        return Err(ExportError::new(errors::ERR_LIVE_SET_HAS_PLUGIN_TRACKS.to_string()));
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

/// The name an export's files take: the set's file's name, or the untitled set's Save As offers, and the song's, made
/// safe in a file's name.
fn export_name(document: &Document) -> String {
    let offer = save_as_offer(document.path());
    let set = offer.file_stem().map(|stem| stem.to_string_lossy().to_string()).unwrap_or_default();
    let words =
        [(fill::NAME, set.as_str().into()), (fill::SONG, document.current_song_name().into())];
    safe_file_name(&named(EXPORT_NAME, &words))
}
