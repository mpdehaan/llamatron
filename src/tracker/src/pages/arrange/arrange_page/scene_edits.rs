// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Inserts, copies and deletes scenes on Arrange.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_model::objects::naming::new_name;
use llamatron_model::objects::scene;
use llamatron_session::document::addresses::SceneRef;
use llamatron_strings::{errors, messages, names};

use super::grid_cursor::{ArrangeGridCursor, GridRow};
use super::ArrangePage;
use crate::dialogs::MessageDialog;
use crate::pages::arrange::arrange_page::edits::{ask_how_patterns_copy, confirm_delete};
use crate::prelude::*;

impl ArrangePage {
    fn new_scene_name(app: &App) -> String {
        let taken: Vec<String> = app
            .session
            .document
            .song()
            .scenes()
            .iter()
            .filter_map(|scene| scene.own(&scene::NAME))
            .collect();
        new_name(names::MSG_NEW_SCENE_WORD, &taken)
    }

    pub(super) fn insert_scene(&mut self, app: &mut App) {
        let index = self.cursor.scene().map_or(0, |scene| scene + 1);
        let name = Self::new_scene_name(app);
        if Self::edited(app, |document| document.add_scene(index, &name)) {
            self.cursor = ArrangeGridCursor::on_name_of_scene(index);
        }
    }

    pub(super) fn copy_scene(&self, app: &mut App) {
        let row = self.scene_index();
        let name = SceneRef { index: row }.name_in(app.session.document.song());
        let title = named(messages::MSG_COPY_SCENE_TITLE, &[(fill::NAME, name.as_str().into())]);
        let copy_at =
            ArrangeGridCursor { row: GridRow::Scene(row + 1), column: self.cursor.column };
        ask_how_patterns_copy(
            app,
            &title,
            Box::new(move |app: &mut App, own: bool| {
                if !ArrangePage::edited(app, |document| document.copy_scene(row)) {
                    return;
                }
                if own {
                    let tracks: Vec<(usize, String)> = app.session.document.song().scenes()
                        [row + 1]
                        .clip_slots()
                        .iter()
                        .map(|(track, _)| (row + 1, track.clone()))
                        .collect();
                    ArrangePage::edited(app, |document| document.give_own_patterns(&tracks));
                }
                app.cursor_to(&copy_at.to_text());
            }),
        );
    }

    pub(super) fn delete_scene(&self, app: &mut App) {
        if Self::scene_count(app) <= 1 {
            let lines = vec![errors::ERR_LAST_SCENE_SHOWN.to_string()];
            app.show_dialog(Box::new(MessageDialog::new(errors::ERR_CANT_DELETE_TITLE, lines)));
            return;
        }
        let row = self.scene_index();
        let scene = &app.session.document.song().scenes()[row];
        let count = scene.clip_slots().len();
        if count > 0 && app.session.transport.is_playing() {
            let lines = vec![errors::ERR_SCENE_PLAYING_SHOWN.to_string()];
            app.show_dialog(Box::new(MessageDialog::new(errors::ERR_CANT_DELETE_TITLE, lines)));
            return;
        }
        let question = named(
            messages::MSG_DELETE_SCENE_QUESTION,
            &[(
                fill::NAME,
                SceneRef { index: row }.name_in(app.session.document.song()).as_str().into(),
            )],
        );
        let mut lines = Vec::new();
        if count > 0 {
            lines.push(named(messages::MSG_ALSO_DELETES_CLIPS, &[(fill::COUNT, count.into())]));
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
