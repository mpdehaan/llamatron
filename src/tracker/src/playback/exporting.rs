// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Exporting the current song: Ctrl+X asks which kind, and the
//! export is written beside the set's file, named <set>_<song> plus what the file is, replacing an earlier one of its kind.
//! A set with no file is saved first; a scene in which every clip loops blocks every export, since it would never end.

use std::path::{Path, PathBuf};

use llamatron_core::editing::described::HasSettings as _;
use llamatron_engine::error::RenderError;
use llamatron_exporters::constants::export_kinds;
use llamatron_exporters::live::{live_set, zipped, DEFAULT_TEMPLATE};
use llamatron_exporters::midi::{clip_tree, song_file, stems, SongFileKind};
use llamatron_model::file::constants::file_format::{InstrumentKind, PatternRowWords};
use llamatron_model::objects::clip;
use llamatron_model::objects::setlist::uses::scene_label;
use llamatron_strings::{errors, messages, names};

use crate::dialogs::{ConfirmDialog, DefaultAnswer, DialogAnswer, ExportDialog, MessageDialog};
use crate::document::Document;
use crate::page_core::everywhere::save_as;
use crate::playback::wav::{fluidsynth_installed, fluidsynth_tracks};
use crate::prelude::*;
use crate::widgets::panels::dialog::TitleKind;

/// The digits a stem's number is written with.
const STEM_DIGITS: usize = 3;

/// How many never-ending scenes the loop errors dialog lists, the rest counted.
const LOOP_ERRORS_SHOWN: usize = 10;

/// Ask which kind of export to write for the current song, and write it; a set with no file is saved first.
pub fn export(app: &mut App) {
    if app.is_drafting() {
        app.refuse(messages::MSG_DRAFT_HELD);
        return;
    }
    let lines = loop_error_lines(app);
    if !lines.is_empty() {
        app.show_dialog(Box::new(MessageDialog::new(errors::ERR_LOOP_SCENES_TITLE, lines)));
        return;
    }
    if app.document.path().is_none() {
        let lines = vec![messages::MSG_SAVE_BEFORE_EXPORT.to_string()];
        let mut asked = Some(());
        let question = ConfirmDialog::new(
            messages::MSG_SAVE_BEFORE_EXPORT_TITLE,
            lines,
            DefaultAnswer::Yes,
            TitleKind::Confirm,
        )
        .then(Box::new(move |app: &mut App, _: &DialogAnswer| {
            if asked.take().is_some() {
                save_as(app, Some(Box::new(choose_export)));
            }
        }));
        app.show_dialog(Box::new(question));
        return;
    }
    choose_export(app);
}

/// Ask which kind of export to write, and write it.
fn choose_export(app: &mut App) {
    let title =
        named(messages::MSG_EXPORT_TITLE, &[(fill::NAME, app.document.current_song_name().into())]);
    let dialog = ExportDialog::new(&title, Box::new(export_chosen));
    app.show_dialog(Box::new(dialog));
}

/// Write the kind of export chosen; the export_kinds::WAV export says first which tracks are in it.
fn export_chosen(app: &mut App, kind: &'static str) {
    if kind != export_kinds::WAV {
        export_as(app, kind);
        return;
    }
    // Tracks through FluidSynth with no FluidSynth to play them are silent in the export, which the question says.
    let mut lines = vec![messages::MSG_WAV_EXPORT_NOTE.to_string()];
    let silent = fluidsynth_tracks(&app.document);
    if !silent.is_empty() && !fluidsynth_installed() {
        lines.push(named(
            messages::MSG_WAV_WITHOUT_FLUIDSYNTH,
            &[(fill::TRACKS, silent.join(messages::MSG_LIST_JOIN).as_str().into())],
        ));
    }
    let question = ConfirmDialog::new(
        messages::MSG_WAV_EXPORT_TITLE,
        lines,
        DefaultAnswer::Yes,
        TitleKind::Confirm,
    )
    .then(Box::new(move |app: &mut App, _: &DialogAnswer| {
        export_as(app, kind);
    }));
    app.show_dialog(Box::new(question));
}

/// Write a kind of export, asking first the first time this session a Live set would be written over, since work done in
/// Live may be in it.
fn export_as(app: &mut App, kind: &'static str) {
    let Some(directory) = app.document.export_directory() else {
        return;
    };
    let name = app.document.export_name();
    let path = shown_path(kind, &directory, &name);
    let earlier = !earlier_files(kind, &directory, &name).is_empty();
    if kind == export_kinds::ABLETON && earlier && !app.session.confirmed_overwrites.contains(&path)
    {
        let shown = path.display().to_string();
        let lines = vec![
            named(messages::MSG_REPLACE_EXPORT_QUESTION, &[(fill::PATH, shown.as_str().into())]),
            messages::MSG_EXPORT_REPLACES_LIVE_WORK.to_string(),
        ];
        let question = ConfirmDialog::new(
            messages::MSG_REPLACE_EXPORT_TITLE,
            lines,
            DefaultAnswer::Yes,
            TitleKind::Confirm,
        )
        .then(Box::new(move |app: &mut App, _: &DialogAnswer| {
            app.session.confirmed_overwrites.push(path.clone());
            write_export(app, kind);
        }));
        app.show_dialog(Box::new(question));
        return;
    }
    write_export(app, kind);
}

/// Write the export, saying where it went, or in a dialog why it could not be written.
fn write_export(app: &mut App, kind: &'static str) {
    match exported(app, kind) {
        Ok(path) => {
            let words = [
                (fill::NAME, label_of(kind).into()),
                (fill::PATH, path.display().to_string().as_str().into()),
            ];
            app.say(&named(messages::MSG_EXPORTED, &words));
        }
        Err(problem) => app.show_dialog(Box::new(MessageDialog::new(
            errors::ERR_CANT_EXPORT_TITLE,
            vec![problem],
        ))),
    }
}

/// Export the current song beside the set's file, replacing an earlier export of its kind, and return where it went.
fn exported(app: &App, kind: &str) -> Result<PathBuf, String> {
    let directory = app
        .document
        .export_directory()
        .ok_or_else(|| errors::ERR_SAVE_BEFORE_EXPORT.to_string())?;
    export_song(&app.document, kind, &directory, None)
}

/// The kinds of export, by the names the command line takes.
pub const EXPORT_KINDS: [&str; 6] = [
    export_kinds::ABLETON,
    InstrumentKind::MIDI,
    export_kinds::STEMS,
    export_kinds::CLIPTREE,
    export_kinds::GM,
    export_kinds::WAV,
];

/// Whether a kind's earlier export is in a directory, which the command line replaces only when told to.
pub fn has_earlier_export(document: &Document, kind: &str, directory: &Path) -> bool {
    !earlier_files(kind, directory, &document.export_name()).is_empty()
}

/// Export a document's current song into a directory as a kind, replacing an earlier export of its kind, and return where
/// it went: what the Export dialog writes, and the command line's --to.
pub fn export_song(
    document: &Document,
    kind: &str,
    directory: &Path,
    template: Option<&[u8]>,
) -> Result<PathBuf, String> {
    let song = document.song();
    if song.track_names().is_empty() || song.scenes().is_empty() {
        return Err(errors::ERR_NOTHING_TO_EXPORT.to_string());
    }
    let grid = document.rendered(None)?;
    let name = document.export_name();
    for earlier in earlier_files(kind, directory, &name) {
        std::fs::remove_file(&earlier)
            .map_err(|error| format!("{}: {error}", earlier.display()))?;
    }
    let refused = |error: RenderError| match error {
        RenderError::Refused(problem) => problem,
    };
    let files: Vec<(String, Vec<u8>)> = match kind {
        export_kinds::ABLETON => {
            let xml = live_set(&grid, template.unwrap_or(DEFAULT_TEMPLATE)).map_err(refused)?;
            vec![(
                named(
                    llamatron_exporters::constants::name_templates::LIVE_SET_FILE,
                    &[(fill::NAME, (name).to_string().into())],
                ),
                zipped(&xml).map_err(|error| error.to_string())?,
            )]
        }
        export_kinds::STEMS => stems(&grid, &name).map_err(refused)?,
        InstrumentKind::MIDI => {
            vec![song_file(&grid, &name, SongFileKind::Plain).map_err(refused)?]
        }
        export_kinds::CLIPTREE => clip_tree(&grid, &name).map_err(refused)?,
        export_kinds::GM => {
            vec![song_file(&grid, &name, SongFileKind::GeneralMidi).map_err(refused)?]
        }
        _ => {
            crate::playback::wav::export(
                document,
                &grid,
                &directory.join(named(
                    crate::constants::name_templates::WAV_FILE,
                    &[(fill::NAME, (name).to_string().into())],
                )),
            )?;
            Vec::new()
        }
    };
    for (file, bytes) in files {
        let path = directory.join(file);
        std::fs::write(&path, bytes).map_err(|error| format!("{}: {error}", path.display()))?;
    }
    Ok(shown_path(kind, directory, &name))
}

/// Where a kind of export goes, as people are shown it: the file, or the files' pattern for the kinds that write several.
fn shown_path(kind: &str, directory: &Path, name: &str) -> PathBuf {
    let file = match kind {
        export_kinds::ABLETON => named(
            llamatron_exporters::constants::name_templates::LIVE_SET_FILE,
            &[(fill::NAME, (name).to_string().into())],
        ),
        export_kinds::STEMS => named(
            llamatron_exporters::constants::name_templates::MIDI_STEM_FILES,
            &[(fill::NAME, (name).to_string().into())],
        ),
        export_kinds::CLIPTREE => named(
            llamatron_exporters::constants::name_templates::MIDI_CLIP_FILES,
            &[(fill::NAME, (name).to_string().into())],
        ),
        export_kinds::GM => named(
            llamatron_exporters::constants::name_templates::MIDI_GM_FILE,
            &[(fill::NAME, (name).to_string().into())],
        ),
        export_kinds::WAV => named(
            crate::constants::name_templates::WAV_FILE,
            &[(fill::NAME, (name).to_string().into())],
        ),
        _ => named(
            llamatron_exporters::constants::name_templates::MIDI_SONG_FILE,
            &[(fill::NAME, (name).to_string().into())],
        ),
    };
    normalized(&directory.join(file))
}

/// A path without its ./ parts, as Python's normpath writes one.
fn normalized(path: &Path) -> PathBuf {
    path.components().filter(|part| !matches!(part, std::path::Component::CurDir)).collect()
}

/// The files an earlier export of a kind left in a directory, and nothing else that is there: the stems' and the clips'
/// files numbered as each export numbers them, so that one never takes the other's.
fn earlier_files(kind: &str, directory: &Path, name: &str) -> Vec<PathBuf> {
    let numbered = |prefix: String, digits: usize| -> Vec<PathBuf> {
        let mut found: Vec<PathBuf> = std::fs::read_dir(directory)
            .map(|entries| {
                entries
                    .filter_map(Result::ok)
                    .map(|entry| entry.file_name().to_string_lossy().to_string())
                    .filter(|file| {
                        let Some(rest) = file.strip_prefix(&prefix) else {
                            return false;
                        };
                        rest.ends_with(".mid")
                            && rest.chars().take(digits).filter(char::is_ascii_digit).count()
                                == digits
                    })
                    .map(|file| directory.join(file))
                    .collect()
            })
            .unwrap_or_default();
        found.sort();
        found
    };
    match kind {
        export_kinds::STEMS => numbered(
            named(
                llamatron_exporters::constants::name_templates::MIDI_STEM_FILE_START,
                &[(fill::NAME, (name).to_string().into())],
            ),
            STEM_DIGITS,
        ),
        export_kinds::CLIPTREE => numbered(
            named(
                llamatron_exporters::constants::name_templates::MIDI_CLIP_FILE_START,
                &[(fill::NAME, (name).to_string().into())],
            ),
            1,
        ),
        _ => {
            let path = shown_path(kind, directory, name);
            if path.exists() {
                vec![path]
            } else {
                Vec::new()
            }
        }
    }
}

/// What people are shown for a kind of export.
fn label_of(kind: &str) -> &'static str {
    match kind {
        export_kinds::ABLETON => names::MSG_ABLETON_EXPORT_LABEL,
        export_kinds::STEMS => names::MSG_STEMS_EXPORT_LABEL,
        export_kinds::CLIPTREE => names::MSG_CLIP_TREE_EXPORT_LABEL,
        export_kinds::GM => names::MSG_GENERAL_MIDI_EXPORT_LABEL,
        export_kinds::WAV => names::MSG_WAV_EXPORT_LABEL,
        _ => names::MSG_MIDI_FILE_EXPORT_LABEL,
    }
}

/// The lines of the loop errors dialog: each scene in which every clip loops and no step can stop its clip, so that the
/// scene would never end, or nothing when every scene can end.
pub fn loop_error_lines(app: &App) -> Vec<String> {
    let setlist = app.document.setlist();
    let song = app.document.song();
    let can_stop = |pattern: &str| {
        setlist
            .pattern(pattern)
            .and_then(|pattern| pattern.row(PatternRowWords::STOP_C1))
            .is_some_and(|steps| steps.iter().any(|step| !step.is_null()))
    };
    let mut scenes = Vec::new();
    for (place, scene) in song.scenes().iter().enumerate() {
        if !scene.every_clip_loops() {
            continue;
        }
        let stops = scene.track_names().iter().any(|track| {
            scene.clip_slot(track).is_some_and(|clip| {
                clip.get(&clip::PATTERNS).iter().any(|pattern| can_stop(pattern))
            })
        });
        if !stops {
            scenes.push(scene_label(place + 1, scene));
        }
    }
    if scenes.is_empty() {
        return scenes;
    }
    let mut lines = vec![errors::ERR_LOOP_SCENES_INTRO.to_string()];
    lines.extend(scenes.iter().take(LOOP_ERRORS_SHOWN).cloned());
    if scenes.len() > LOOP_ERRORS_SHOWN {
        lines.push(named(
            errors::ERR_AND_MORE,
            &[(fill::COUNT, (scenes.len() - LOOP_ERRORS_SHOWN).into())],
        ));
    }
    lines
}
