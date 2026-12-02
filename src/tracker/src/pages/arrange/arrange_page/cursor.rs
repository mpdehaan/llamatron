// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Where Arrange's cursor is: the tracks and places of the grid, and moving among them past the + of a group.

use llamatron_model::objects::song::ClipSlot;

use super::grid_cursor::{GridColumn, GridRow};
use super::{ArrangePage, Place};
use crate::keys::stepping::{Direction, Step};
use crate::page_core::app::App;

impl ArrangePage {
    /// The tracks' names as Arrange shows them, the melodic tracks first and then the drum tracks.
    pub(super) fn tracks(app: &App) -> Vec<String> {
        app.document
            .song()
            .shown_tracks()
            .into_iter()
            .map(|(name, _)| name.clone())
            .collect()
    }

    /// What each column after the scene names holds: the melodic tracks, then beyond the double line the drum tracks; a
    /// group with no tracks holds a + in their place, where I makes its first track.
    pub(super) fn places(app: &App) -> Vec<Place> {
        let melodic = app.document.song().melodic_count();
        let names = Self::tracks(app);
        let group = |names: &[String], drum: bool| -> Vec<Place> {
            if names.is_empty() {
                vec![Place::Add { drum }]
            } else {
                names.iter().cloned().map(Place::Track).collect()
            }
        };
        let mut places = group(&names[..melodic], false);
        places.extend(group(&names[melodic..], true));
        places
    }

    /// The track a column holds, or None for a + column or past the end.
    pub(super) fn track_at(app: &App, place: usize) -> Option<String> {
        match Self::places(app).into_iter().nth(place) {
            Some(Place::Track(name)) => Some(name),
            _ => None,
        }
    }

    /// The track under the cursor's column, or None on a + column.
    pub(super) fn cursor_track(&self, app: &App) -> Option<String> {
        Self::track_at(app, self.track_place())
    }

    /// The column a track is in.
    pub(super) fn place_of(app: &App, track: &str) -> Option<usize> {
        Self::places(app)
            .iter()
            .position(|place| *place == Place::Track(track.to_string()))
    }

    /// The first column of the drum group, at the double line's right: after the main tracks, or after the melodic +.
    pub(super) fn drum_start(app: &App) -> usize {
        app.document.song().melodic_count().max(1)
    }

    /// The + column the cursor is on, by the kind of track it stands for, or None elsewhere.
    pub(super) fn plus_here(&self, app: &App) -> Option<bool> {
        if !self.on_header() || self.on_corner() {
            return None;
        }
        match Self::places(app).into_iter().nth(self.track_place()) {
            Some(Place::Add { drum }) => Some(drum),
            _ => None,
        }
    }

    /// The clip in the cell of a scene's row and a track's column that the cursor is on, if it holds one.
    pub(super) fn cursor_clip<'a>(&self, app: &'a App) -> Option<&'a ClipSlot> {
        let track = self.cursor_track(app)?;
        Self::clip(app, self.cursor.scene()?, &track)
    }

    pub(super) fn scene_count(app: &App) -> usize {
        app.document.song().scenes().len()
    }

    pub(super) fn on_header(&self) -> bool {
        self.cursor.row == GridRow::Header
    }

    pub(super) fn on_corner(&self) -> bool {
        self.on_header() && !self.in_a_track_column()
    }

    /// Whether the cursor is on the cell of a scene and of a track's place.
    pub(super) fn on_clip_cell(&self, scene: usize, place: usize) -> bool {
        self.cursor.scene() == Some(scene) && self.cursor.place() == Some(place)
    }

    pub(super) fn on_track_plus(&self, app: &App) -> bool {
        self.plus_here(app).is_some()
    }

    pub(super) fn on_scene_name(&self) -> bool {
        !self.on_header() && !self.in_a_track_column()
    }

    pub(super) fn in_a_track_column(&self) -> bool {
        self.cursor.place().is_some()
    }

    /// The place of the cursor's column, or the first from the scene names.
    pub(super) fn track_place(&self) -> usize {
        self.cursor.place().unwrap_or(0)
    }

    /// Keep the cursor on a cell that the grid has.
    pub(super) fn clamp(&mut self, app: &App) {
        self.cursor.row = self.cursor.row.clamped(Self::scene_count(app));
        self.cursor.column = self.cursor.column.clamped(Self::places(app).len());
        if self.on_header() {
            // The corner plays the song, so nothing is there where it does not play in real time.
            if self.on_corner() && !Self::real_time_on(app) {
                self.cursor.column = GridColumn::Place(0);
            }
            return;
        }
        // Under the header a + column holds nothing, so the cursor stops on the nearest track, or the scene's name.
        if let Some(place) = self.cursor.place() {
            if Self::track_at(app, place).is_none() {
                let nearest =
                    Self::track_before(app, place).or_else(|| Self::track_after(app, place));
                self.cursor.column = nearest.map_or(GridColumn::SceneNames, GridColumn::Place);
            }
        }
    }

    /// The nearest place to the left of one that holds a track rather than a +.
    fn track_before(app: &App, place: usize) -> Option<usize> {
        (0..place)
            .rev()
            .find(|each| Self::track_at(app, *each).is_some())
    }

    /// The nearest place to the right of one that holds a track rather than a +.
    fn track_after(app: &App, place: usize) -> Option<usize> {
        (place + 1..Self::places(app).len()).find(|each| Self::track_at(app, *each).is_some())
    }

    /// An arrow on the grid: Up and Down a scene, Left and Right a column, passing over a + column, then kept inside the
    /// grid.
    pub(super) fn move_cursor(&mut self, app: &App, direction: Direction) {
        let step = direction.step();
        if direction.is_vertical() {
            self.cursor.row = self.cursor.row.stepped(Self::scene_count(app), step);
        } else {
            self.cursor.column = self.column_beside(app, step);
        }
        self.clamp(app);
    }

    /// The column Left or Right goes to. Under the header a + column holds nothing, so they pass over it onto the track
    /// beyond, or the scene's name, staying put where there is nothing beyond.
    fn column_beside(&self, app: &App, step: Step) -> GridColumn {
        let from = self.cursor.column;
        let beside = from.stepped(Self::places(app).len(), step);
        let GridColumn::Place(place) = beside else {
            return beside;
        };
        if self.on_header() || Self::track_at(app, place).is_some() {
            return beside;
        }
        match step {
            Step::Back => {
                Self::track_before(app, place).map_or(GridColumn::SceneNames, GridColumn::Place)
            }
            Step::Forward => Self::track_after(app, place).map_or(from, GridColumn::Place),
        }
    }

    pub(super) fn clip<'a>(app: &'a App, index: usize, track: &str) -> Option<&'a ClipSlot> {
        app.document.song().scenes().get(index)?.clip_slot(track)
    }
}
