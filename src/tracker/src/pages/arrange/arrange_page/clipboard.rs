// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Cuts a scene, a track or a clip on Arrange, and pastes it.

use llamatron_model::objects::clip::ClipSlot;
use llamatron_session::document::addresses::SceneRef;
use llamatron_session::document::clip_slots::ArrangeCell;
use llamatron_strings::messages;

use super::grid_cursor::{GridColumn, GridRow};
use super::{ArrangeColumn, ArrangePage, CutClipboard, CutTarget};
use crate::prelude::*;

impl ArrangePage {
    /// Nothing moves until the paste, so that a cut and its paste are one undo step.
    pub(super) fn start_cut(&mut self, app: &mut App, what: CutTarget) {
        let row = self.scene_index();
        let track = self.cursor_track(app).unwrap_or_default();
        let name = match what {
            CutTarget::Scene => named(
                messages::MSG_CUT_SCENE,
                &[(
                    fill::NAME,
                    SceneRef { index: row }.name_in(app.session.document.song()).as_str().into(),
                )],
            ),
            CutTarget::Track => {
                named(messages::MSG_CUT_TRACK, &[(fill::NAME, track.as_str().into())])
            }
            CutTarget::Clip => {
                let clip =
                    Self::clip(app, row, &track).map_or(String::new(), ClipSlot::display_name);
                named(messages::MSG_CUT_CLIP, &[(fill::NAME, clip.as_str().into())])
            }
        };
        self.cut = Some(CutClipboard { what, row, track });
        app.say(&name);
    }

    pub(super) fn paste_cut(&mut self, app: &mut App) {
        let Some(cut) = self.cut.take() else { return };
        let to_row = self.scene_index();
        let moved = match cut.what {
            CutTarget::Scene => {
                let to = app.session.document.move_scene_after(cut.row, to_row);
                self.cursor.row = GridRow::Scene(to);
                Ok(None)
            }
            CutTarget::Track => {
                let after = match Self::places(app).into_iter().nth(self.track_place()) {
                    Some(ArrangeColumn::Track(name)) => Some(name),
                    _ => None,
                };
                let after = after.ok_or(messages::MSG_PASTE_TRACK_AMONG_ITS_KIND.to_string());
                let moved = after
                    .and_then(|after| app.session.document.move_track_after(&cut.track, &after));
                if let (Ok(()), Some(place)) = (&moved, Self::place_of(app, &cut.track)) {
                    self.cursor.column = GridColumn::Place(place);
                }
                moved.map(|()| None)
            }
            CutTarget::Clip => match self.cursor_track(app) {
                Some(to_track) => app.session.document.move_clip(
                    ArrangeCell { scene: cut.row, track: &cut.track },
                    ArrangeCell { scene: to_row, track: &to_track },
                ),
                None => Err(messages::MSG_PASTE_NEEDS_AN_EMPTY_CELL.to_string()),
            },
        };
        match moved {
            Ok(said) => said.into_iter().for_each(|said| app.say(&said)),
            Err(problem) => {
                self.cut = Some(cut);
                app.refuse(&problem);
            }
        }
    }

    pub(super) fn column_track(&self, app: &App) -> Option<String> {
        if !self.in_a_track_column() || self.on_corner() {
            return None;
        }
        self.cursor_track(app)
    }
}
