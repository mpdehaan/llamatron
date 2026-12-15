// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The export's questions: a set with no file saved first, a song whose scenes would never end refused, the kind of
//! export chosen, the tracks a WAV export leaves silent told, and a Live set written over asked first; then the export,
//! written by the session, and where it went.

use std::path::PathBuf;

use llamatron_exporters::constants::export_kinds;
use llamatron_session::playback::exporting::{
    earlier_files, export_song, label_of, loop_error_lines, shown_path,
};
use llamatron_session::playback::wav::{fluidsynth_installed, fluidsynth_tracks};
use llamatron_strings::{errors, messages};

use crate::dialogs::{ConfirmDialog, DefaultAnswer, ExportDialog, MessageDialog};
use crate::page_core::everywhere::save_as;
use crate::prelude::*;
use crate::widgets::panels::dialog::TitleKind;

/// Ask which kind of export to write for the current song, and write it; a set with no file is saved first.
pub(crate) fn export(app: &mut App) {
    if app.session.is_drafting() {
        app.refuse(messages::MSG_DRAFT_HELD);
        return;
    }
    let lines = loop_error_lines(&app.session.document);
    if !lines.is_empty() {
        app.show_dialog(Box::new(MessageDialog::new(errors::ERR_LOOP_SCENES_TITLE, lines)));
        return;
    }
    if app.session.document.path().is_none() {
        let lines = vec![messages::MSG_SAVE_BEFORE_EXPORT.to_string()];
        let mut asked = Some(());
        let question = ConfirmDialog::new(
            messages::MSG_SAVE_BEFORE_EXPORT_TITLE,
            lines,
            DefaultAnswer::Yes,
            TitleKind::Confirm,
        )
        .then(move |app: &mut App| {
            if asked.take().is_some() {
                save_as(app, Some(Box::new(choose_export)));
            }
        });
        app.show_dialog(Box::new(question));
        return;
    }
    choose_export(app);
}

/// Ask which kind of export to write, and write it.
fn choose_export(app: &mut App) {
    let title = named(
        messages::MSG_EXPORT_TITLE,
        &[(fill::NAME, app.session.document.current_song_name().into())],
    );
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
    let silent = fluidsynth_tracks(&app.session.document);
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
    .then(move |app: &mut App| export_as(app, kind));
    app.show_dialog(Box::new(question));
}

/// Write a kind of export, asking first the first time this session a Live set would be written over, since work done in
/// Live may be in it.
fn export_as(app: &mut App, kind: &'static str) {
    let Some(directory) = app.session.document.export_directory() else {
        return;
    };
    let name = app.session.document.export_name();
    let path = shown_path(kind, &directory, &name);
    let earlier = !earlier_files(kind, &directory, &name).is_empty();
    if kind == export_kinds::ABLETON && earlier && !app.view.confirmed_overwrites.contains(&path) {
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
        .then(move |app: &mut App| {
            app.view.confirmed_overwrites.push(path.clone());
            write_export(app, kind);
        });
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
        .session
        .document
        .export_directory()
        .ok_or_else(|| errors::ERR_SAVE_BEFORE_EXPORT.to_string())?;
    export_song(&app.session.document, kind, &directory, None)
}
