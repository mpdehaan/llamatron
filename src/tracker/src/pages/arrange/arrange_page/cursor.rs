// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Where Arrange's cursor is: the tracks and places of the grid, and moving among them past the + of a group.

use super::{App, ArrangePage, ClipSlot, Place, FIRST_TRACK_COLUMN, HEADER_ROW, SCENE_COLUMN};
use crate::ui::stepping::{Direction, Step};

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

    pub(super) fn scene_count(app: &App) -> i64 {
        app.document.song().scenes().len() as i64
    }

    pub(super) fn on_header(&self) -> bool {
        self.row.get() == HEADER_ROW
    }

    pub(super) fn on_corner(&self) -> bool {
        self.on_header() && self.column.get() == SCENE_COLUMN
    }

    pub(super) fn on_track_plus(&self, app: &App) -> bool {
        self.plus_here(app).is_some()
    }

    pub(super) fn on_scene_name(&self) -> bool {
        !self.on_header() && self.column.get() == SCENE_COLUMN
    }

    pub(super) fn in_a_track_column(&self) -> bool {
        self.column.get() != SCENE_COLUMN
    }

    pub(super) fn track_place(&self) -> usize {
        self.column.get().saturating_sub(FIRST_TRACK_COLUMN)
    }

    pub(super) fn clamp(&self, app: &App) {
        let row = self.row.get().clamp(HEADER_ROW, Self::scene_count(app) - 1);
        self.row.set(row);
        let last_column = Self::places(app).len() - 1 + FIRST_TRACK_COLUMN;
        if self.on_header() {
            let first = if Self::real_time_on(app) {
                SCENE_COLUMN
            } else {
                FIRST_TRACK_COLUMN
            };
            self.column.set(self.column.get().clamp(first, last_column));
            return;
        }
        // Under the header a + column holds nothing, so the cursor stops on the nearest track, or the scene's name.
        let mut column = self.column.get().min(last_column);
        if column != SCENE_COLUMN && !Self::column_holds_track(app, column) {
            let left = (FIRST_TRACK_COLUMN..column)
                .rev()
                .find(|each| Self::column_holds_track(app, *each));
            let right =
                (column + 1..=last_column).find(|each| Self::column_holds_track(app, *each));
            column = left.or(right).unwrap_or(SCENE_COLUMN);
        }
        self.column.set(column);
    }

    /// Whether a column of the grid holds a track rather than a +.
    pub(super) fn column_holds_track(app: &App, column: usize) -> bool {
        column >= FIRST_TRACK_COLUMN && Self::track_at(app, column - FIRST_TRACK_COLUMN).is_some()
    }

    /// An arrow on the grid: Up and Down a scene, Left and Right a column, passing over a + column, then kept inside the
    /// grid.
    pub(super) fn move_cursor(&self, app: &App, direction: Direction) {
        let from = self.column.get();
        let step = direction.step();
        if direction.is_vertical() {
            self.row.set(self.row.get() + step.offset());
        } else {
            let column = match step {
                Step::Back => from.saturating_sub(1),
                Step::Forward => from + 1,
            };
            self.column.set(column);
            self.step_over_plus(app, step, from);
        }
        self.clamp(app);
    }

    /// Under the header a + column holds nothing, so Left and Right pass over it onto the track beyond, or the scene's
    /// name, staying put where there is nothing beyond.
    fn step_over_plus(&self, app: &App, step: Step, from: usize) {
        if self.on_header()
            || !self.in_a_track_column()
            || Self::column_holds_track(app, self.column.get())
        {
            return;
        }
        let last_column = Self::places(app).len() - 1 + FIRST_TRACK_COLUMN;
        let beyond = if step == Step::Back {
            (SCENE_COLUMN..self.column.get())
                .rev()
                .find(|each| *each == SCENE_COLUMN || Self::column_holds_track(app, *each))
        } else {
            (self.column.get() + 1..=last_column).find(|each| Self::column_holds_track(app, *each))
        };
        self.column.set(beyond.unwrap_or(from));
    }

    pub(super) fn clip<'a>(app: &'a App, index: usize, track: &str) -> Option<&'a ClipSlot> {
        app.document
            .song()
            .scenes()
            .get(index)?
            .get_clip_slot(track)
    }
}
