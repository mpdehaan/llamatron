// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Arrange page's edits of a scene: a new one, a copy and a removal.

use llamatron_model::file::data::Data;
use llamatron_model::objects::naming::new_name;
use llamatron_names::{file_format, fill};
use llamatron_strings::{errors, messages, named, names};

use super::{ArrangePage, SCENE_COLUMN};
use crate::dialogs::MessageDialog;
use crate::page_core::app::App;
use crate::pages::arrange::arrange_page::edits::{
    ask_how_patterns_copy, confirm_delete, cursor_row,
};

impl ArrangePage {
    /// The name for a new scene: the scene word and one more than the highest number in use.
    fn new_scene_name(app: &App) -> String {
        let taken: Vec<String> = app
            .document
            .song()
            .scenes()
            .iter()
            .filter_map(|scene| {
                scene
                    .stored_value(file_format::FileLayout::NAME)
                    .and_then(Data::as_str)
                    .map(str::to_string)
            })
            .collect();
        new_name(names::MSG_NEW_SCENE_WORD, &taken)
    }

    /// Insert a scene after the cursor's, and move onto its name.
    pub(super) fn insert_scene(&mut self, app: &mut App) {
        let index = (self.row + 1).max(0) as usize;
        let name = Self::new_scene_name(app);
        if Self::edited(app, |document| document.add_scene(index, &name)) {
            self.row = index as i64;
            self.column = SCENE_COLUMN;
        }
    }

    /// Ask whether a copy of the cursor's scene shares its patterns or gets copies of them, then put the copy right below
    /// it and move onto it.
    pub(super) fn copy_scene(&self, app: &mut App) {
        let row = self.row.max(0) as usize;
        let name = super::scene_name(&app.document.song().scenes()[row], row);
        let title = named(
            messages::MSG_COPY_SCENE_TITLE,
            &[(fill::NAME, name.as_str().into())],
        );
        let column = self.column;
        ask_how_patterns_copy(
            app,
            &title,
            Box::new(move |app: &mut App, own: bool| {
                if !ArrangePage::edited(app, |document| document.copy_scene(row)) {
                    return;
                }
                if own {
                    let tracks: Vec<(usize, String)> = app.document.song().scenes()[row + 1]
                        .clip_slots()
                        .iter()
                        .map(|(track, _)| (row + 1, track.clone()))
                        .collect();
                    ArrangePage::edited(app, |document| document.give_own_patterns(&tracks));
                }
                app.cursor_to(&cursor_row(row as i64 + 1, column));
            }),
        );
    }

    /// Delete the cursor's scene after asking, never the song's last.
    pub(super) fn delete_scene(&self, app: &mut App) {
        if Self::scene_count(app) <= 1 {
            let lines = vec![errors::ERR_LAST_SCENE_SHOWN.to_string()];
            app.show_dialog(Box::new(MessageDialog::new(
                errors::ERR_CANT_DELETE_TITLE,
                lines,
            )));
            return;
        }
        let row = self.row.max(0) as usize;
        let scene = &app.document.song().scenes()[row];
        let count = scene.clip_slots().len();
        // A scene with clips is never deleted from under the song playing it.
        if count > 0 && app.transport.is_playing() {
            let lines = vec![errors::ERR_SCENE_PLAYING_SHOWN.to_string()];
            app.show_dialog(Box::new(MessageDialog::new(
                errors::ERR_CANT_DELETE_TITLE,
                lines,
            )));
            return;
        }
        let question = named(
            messages::MSG_DELETE_SCENE_QUESTION,
            &[(fill::NAME, super::scene_name(scene, row).as_str().into())],
        );
        let mut lines = Vec::new();
        if count > 0 {
            lines.push(named(
                messages::MSG_ALSO_DELETES_CLIPS,
                &[(fill::COUNT, count.into())],
            ));
        }
        confirm_delete(
            app,
            &question,
            lines,
            Box::new(move |app: &mut App| {
                ArrangePage::edited(app, |document| document.remove_scene(row))
            }),
        );
    }
}
