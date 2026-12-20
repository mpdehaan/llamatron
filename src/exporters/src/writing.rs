// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! An export written: the open set's current song played into clips from a seed drawn afresh, which its sound also
//! takes, and written into a folder as a kind of export, its files named from the set's file and the song, a file of
//! the same name written over.

use std::path::{Path, PathBuf};

use llamatron_document::saving::save_as_offer;
use llamatron_document::Document;
use llamatron_engine::error::RenderError;
use llamatron_engine::realizer::{draw_seed, SongRealizer};
use llamatron_math::MersenneTwister;
use llamatron_strings::text::fill;
use llamatron_strings::{errors, named};

use crate::constants::export_kinds::ExportKind;
use crate::constants::name_templates::EXPORT_NAME;
use crate::live::{live_set, zipped, DEFAULT_TEMPLATE};
use crate::midi::{clip_tree, song_file, stems, MidiExport, SongFileKind};
use crate::wav;

impl ExportKind {
    /// Write the current song's export of this kind into a folder, and the path a person is shown for it: its file, or
    /// its files' pattern; refused where the song has no track or no scene, or a file cannot be written.
    pub fn write(self, document: &Document, folder: &Path) -> Result<PathBuf, String> {
        let song = document.song();
        if song.track_names().is_empty() || song.scenes().is_empty() {
            return Err(errors::ERR_NOTHING_TO_EXPORT.to_string());
        }
        let seed = draw_seed(&mut MersenneTwister::unseeded());
        let grid =
            SongRealizer::new(document.setlist(), song, Some(seed)).render().map_err(said)?;
        let name = export_name(document);
        let files: Vec<MidiExport> = match self {
            ExportKind::LiveSet => {
                let xml = live_set(&grid, DEFAULT_TEMPLATE).map_err(said)?;
                let bytes = zipped(&xml).map_err(|problem| problem.to_string())?;
                vec![(self.file_name(&name), bytes)]
            }
            ExportKind::Stems => stems(&grid, &name).map_err(said)?,
            ExportKind::Multitrack => {
                vec![song_file(&grid, &name, SongFileKind::Plain).map_err(said)?]
            }
            ExportKind::Clips => clip_tree(&grid, &name).map_err(said)?,
            ExportKind::GeneralMidi => {
                vec![song_file(&grid, &name, SongFileKind::GeneralMidi).map_err(said)?]
            }
            ExportKind::Wav => {
                wav::export(document, &grid, seed, &folder.join(self.file_name(&name)))?;
                Vec::new()
            }
        };
        for (file, bytes) in files {
            let path = folder.join(file);
            std::fs::write(&path, bytes)
                .map_err(|problem| format!("{}: {problem}", path.display()))?;
        }
        Ok(self.shown_path(document, folder))
    }

    /// The path a person is shown for the current song's export of this kind in a folder: its file, or its files'
    /// pattern.
    pub(crate) fn shown_path(self, document: &Document, folder: &Path) -> PathBuf {
        folder.join(self.file_name(&export_name(document)))
    }

    /// The kind's file, or its files' pattern, for an export's name.
    fn file_name(self, name: &str) -> String {
        named(self.files(), &[(fill::NAME, name.into())])
    }
}

/// The name an export's files take: the set's file's name, or the untitled set's Save As offers, and the song's.
fn export_name(document: &Document) -> String {
    let offer = save_as_offer(document.path());
    let set = offer.file_stem().map(|stem| stem.to_string_lossy().to_string()).unwrap_or_default();
    let words =
        [(fill::NAME, set.as_str().into()), (fill::SONG, document.current_song_name().into())];
    named(EXPORT_NAME, &words)
}

/// A song that cannot be played into clips, said as its refusal says it.
fn said(error: RenderError) -> String {
    match error {
        RenderError::Refused(problem) => problem,
    }
}
