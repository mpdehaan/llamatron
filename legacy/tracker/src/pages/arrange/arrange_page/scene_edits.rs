// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Inserts, copies and deletes scenes on Arrange.

use llamatron_session::document::addresses::SceneRef;
use llamatron_session::document::arrangement::{CopiedPatterns, DeleteQuestion};
use llamatron_strings::{errors, messages};

use super::grid_cursor::{ArrangeGridCursor, GridRow};
use super::ArrangePage;
use crate::dialogs::MessageDialog;
use crate::pages::arrange::arrange_page::edits::{ask_how_patterns_copy, confirm_delete};
use crate::prelude::*;

impl ArrangePage {
    pub(super) fn insert_scene(&mut self, app: &mut App) {
        let index = self.cursor.scene().map_or(0, |scene| scene + 1);
        app.session.document.insert_scene(index);
        self.cursor = ArrangeGridCursor::on_name_of_scene(index);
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
            Box::new(move |app: &mut App, copies: CopiedPatterns| {
                if ArrangePage::edited(app, |document| document.copy_scene(row, copies)) {
                    app.cursor_to(&copy_at.to_text());
                }
            }),
        );
    }

    pub(super) fn delete_scene(&self, app: &mut App) {
        let row = self.scene_index();
        let playing = app.session.transport.is_playing();
        if let Some(refusal) = app.session.document.scene_refusal(row, playing) {
            let lines = vec![refusal.to_string()];
            app.show_dialog(Box::new(MessageDialog::new(errors::ERR_CANT_DELETE_TITLE, lines)));
            return;
        }
        let DeleteQuestion { question, lines } = app.session.document.scene_deletion(row);
        confirm_delete(
            app,
            &question,
            lines,
            Box::new(move |app: &mut App| {
                app.session.document.remove_scene(row);
                true
            }),
        );
    }
}
