// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Cut and paste on Arrange: a scene, track or clip cut, and pasted among its kind.

use llamatron_model::file::data::Data;
use llamatron_model::objects::song::ClipSlot;
use llamatron_names::file_format::ClipSlotSetting;
use llamatron_names::fill;
use llamatron_strings::{messages, named};

use super::grid_cursor::{GridColumn, GridRow};
use super::{move_scene_to, scene_name, ArrangePage, Cut, CutTarget, Place};
use crate::page_core::app::App;

impl ArrangePage {
    /// Mark the scene, track or clip under the cursor as cut, for P to paste where the cursor then is; nothing moves until
    /// it is pasted, so that a cut and its paste are one step to undo.
    pub(super) fn start_cut(&mut self, app: &mut App, what: CutTarget) {
        let row = self.scene_index();
        let track = self.cursor_track(app).unwrap_or_default();
        let name = match what {
            CutTarget::Scene => named(
                messages::MSG_CUT_SCENE,
                &[(
                    fill::NAME,
                    scene_name(&app.document.song().scenes()[row], row)
                        .as_str()
                        .into(),
                )],
            ),
            CutTarget::Track => named(
                messages::MSG_CUT_TRACK,
                &[(fill::NAME, track.as_str().into())],
            ),
            CutTarget::Clip => {
                let clip =
                    Self::clip(app, row, &track).map_or(String::new(), ClipSlot::display_name);
                named(
                    messages::MSG_CUT_CLIP,
                    &[(fill::NAME, clip.as_str().into())],
                )
            }
        };
        self.cut = Some(Cut { what, row, track });
        app.say(&name);
    }

    /// Put what was cut where the cursor is: a scene before the scene under the cursor, a track before the track under it,
    /// a clip into the empty cell under it, as one step; what cannot go there is refused.
    pub(super) fn paste_cut(&mut self, app: &mut App) {
        let Some(cut) = self.cut.take() else { return };
        let to_row = self.scene_index();
        match cut.what {
            CutTarget::Scene => {
                // After the scene under the cursor, as I inserts one.
                let to = if to_row >= cut.row {
                    to_row
                } else {
                    to_row + 1
                };
                Self::change_song(app, |song| move_scene_to(song, cut.row, to));
                self.cursor.row = GridRow::Scene(to);
            }
            CutTarget::Track => {
                // A track pastes only among its own kind, after the track under the cursor, as I inserts one.
                let drum = Self::is_drum_track(app, &cut.track);
                let after = match Self::places(app).into_iter().nth(self.track_place()) {
                    Some(Place::Track(name)) if Self::is_drum_track(app, &name) == drum => {
                        Some(name)
                    }
                    _ => None,
                };
                let Some(after) = after else {
                    self.cut = Some(cut);
                    app.refuse(messages::MSG_PASTE_TRACK_AMONG_ITS_KIND);
                    return;
                };
                let name = cut.track.clone();
                Self::change_song(app, |song| {
                    if after == name {
                        return;
                    }
                    let tracks = song.tracks();
                    let next = tracks
                        .iter()
                        .position(|(held, _)| *held == after)
                        .and_then(|at| tracks.get(at + 1))
                        .map(|(held, _)| held.clone());
                    // A track already right after the one under the cursor stays where it is.
                    if next.as_deref() != Some(name.as_str()) {
                        song.move_track_before(&name, next.as_deref());
                    }
                });
                if let Some(place) = Self::place_of(app, &name) {
                    self.cursor.column = GridColumn::Place(place);
                }
            }
            CutTarget::Clip => {
                let Some(to_track) = self.cursor_track(app) else {
                    self.cut = Some(cut);
                    app.refuse(messages::MSG_PASTE_NEEDS_AN_EMPTY_CELL);
                    return;
                };
                if Self::clip(app, to_row, &to_track).is_some() {
                    self.cut = Some(cut);
                    app.refuse(messages::MSG_PASTE_NEEDS_AN_EMPTY_CELL);
                    return;
                }
                self.move_clip(app, (cut.row, &cut.track), (to_row, &to_track));
            }
        }
    }

    /// Move a clip from one cell to an empty one as one step, dropping its grab where grabbing there would go round in a
    /// circle, and saying so.
    pub(super) fn move_clip(&mut self, app: &mut App, from: (usize, &str), to: (usize, &str)) {
        let ((from_row, from_track), (to_row, to_track)) = (from, to);
        let circles =
            |grab: &str| grab == to_track || Self::grab_circles(app, to_row, to_track, grab);
        let grab = Self::clip(app, from_row, from_track)
            .and_then(|clip| clip.stored_value(ClipSlotSetting::GRAB_TRACK))
            .and_then(Data::as_str)
            .map(str::to_string);
        let dropped = grab.filter(|grab| circles(grab));
        let clears = dropped.is_some();
        let (from_track, to_track) = (from_track.to_string(), to_track.to_string());
        Self::change_song(app, |song| {
            if let Some(mut clip) = song.take_clip(from_row, &from_track) {
                if clears {
                    clip.set_written(ClipSlotSetting::GRAB_TRACK, None);
                }
                song.put_clip(to_row, &to_track, clip);
            }
        });
        if let Some(track) = dropped {
            app.say(&named(
                messages::MSG_PASTED_WITHOUT_GRAB,
                &[(fill::TRACK, track.as_str().into())],
            ));
        }
    }

    /// The track the cursor's column belongs to, anywhere in the column, or None on the scene names.
    pub(super) fn column_track(&self, app: &App) -> Option<String> {
        if !self.in_a_track_column() || self.on_corner() {
            return None;
        }
        self.cursor_track(app)
    }
}
