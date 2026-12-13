// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Moves Arrange's cursor, and finds what it is on.

use llamatron_model::objects::clip::ClipSlot;

use super::grid_cursor::{GridColumn, GridRow};
use super::{ArrangeColumn, ArrangePage};
use crate::keys::stepping::ArrowDirection;
use crate::prelude::*;

impl ArrangePage {
    pub(super) fn tracks(app: &App) -> Vec<String> {
        app.session
            .document
            .song()
            .shown_tracks()
            .into_iter()
            .map(|(name, _)| name.clone())
            .collect()
    }

    pub(super) fn places(app: &App) -> Vec<ArrangeColumn> {
        let melodic = app.session.document.song().melodic_count();
        let names = Self::tracks(app);
        let (main, drums) = names.split_at(melodic);
        let mut places = Vec::new();
        places.extend(main.iter().cloned().map(ArrangeColumn::Track));
        places.push(ArrangeColumn::Add { drum: false });
        places.extend(drums.iter().cloned().map(ArrangeColumn::Track));
        places.push(ArrangeColumn::Add { drum: true });
        places
    }

    pub(super) fn track_at(app: &App, place: usize) -> Option<String> {
        match Self::places(app).into_iter().nth(place) {
            Some(ArrangeColumn::Track(name)) => Some(name),
            _ => None,
        }
    }

    pub(super) fn cursor_track(&self, app: &App) -> Option<String> {
        Self::track_at(app, self.track_place())
    }

    pub(super) fn place_of(app: &App, track: &str) -> Option<usize> {
        Self::places(app).iter().position(|place| *place == ArrangeColumn::Track(track.to_string()))
    }

    /// The place after the main tracks and their +.
    pub(super) fn drum_start(app: &App) -> usize {
        app.session.document.song().melodic_count() + 1
    }

    pub(super) fn plus_under_cursor(&self, app: &App) -> Option<bool> {
        match Self::places(app).into_iter().nth(self.cursor.place()?) {
            Some(ArrangeColumn::Add { drum }) => Some(drum),
            _ => None,
        }
    }

    pub(super) fn cursor_clip<'a>(&self, app: &'a App) -> Option<&'a ClipSlot> {
        let track = self.cursor_track(app)?;
        Self::clip(app, self.cursor.scene()?, &track)
    }

    pub(super) fn scene_count(app: &App) -> usize {
        app.session.document.song().scenes().len()
    }

    pub(super) fn on_header(&self) -> bool {
        self.cursor.row == GridRow::Header
    }

    pub(super) fn on_corner(&self) -> bool {
        self.on_header() && !self.in_a_track_column()
    }

    pub(super) fn on_clip_cell(&self, scene: usize, place: usize) -> bool {
        self.cursor.scene() == Some(scene) && self.cursor.place() == Some(place)
    }

    pub(super) fn on_track_plus(&self, app: &App) -> bool {
        self.plus_under_cursor(app).is_some()
    }

    pub(super) fn on_scene_name(&self) -> bool {
        !self.on_header() && !self.in_a_track_column()
    }

    pub(super) fn in_a_track_column(&self) -> bool {
        self.cursor.place().is_some()
    }

    pub(super) fn track_place(&self) -> usize {
        self.cursor.place().unwrap_or(0)
    }

    pub(super) fn clamp(&mut self, app: &App) {
        self.cursor.row = self.cursor.row.clamped(Self::scene_count(app));
        self.cursor.column = self.cursor.column.clamped(Self::places(app).len());
        // The corner shows a button only if the song plays in real time.
        if self.on_corner() && !Self::real_time_on(app) {
            self.cursor.column = GridColumn::Place(0);
        }
    }

    pub(super) fn move_cursor(&mut self, app: &App, direction: ArrowDirection) {
        let step = direction.step();
        if direction.is_vertical() {
            self.cursor.row = self.cursor.row.stepped(Self::scene_count(app), step);
        } else {
            self.cursor.column = self.cursor.column.stepped(Self::places(app).len(), step);
        }
        self.clamp(app);
    }

    pub(super) fn clip<'a>(app: &'a App, index: usize, track: &str) -> Option<&'a ClipSlot> {
        app.session.document.song().scenes().get(index)?.clip_slot(track)
    }
}
