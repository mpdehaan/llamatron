// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! How Arrange fits its page: each track's width and each scene's lines, the tracks and scenes that show, and the
//! scroll that keeps the cursor's cell among them.

use std::ops::Range;

use super::{ArrangePage, CELL_WIDTH, COLUMN_EXTRA, HEADER_LINES, SCENE_LINES, SCENE_WIDTH};
use crate::page_core::app::App;
use crate::pages::arrange::details::{CellPlace, DetailsLayout};
use crate::widgets::viewport::{Follow, SizedWindow, Window};

/// The cells the tracks have beside the scene names, in a width.
fn tracks_room(width: usize) -> usize {
    width.saturating_sub(SCENE_WIDTH + 1)
}

impl ArrangePage {
    pub(super) fn track_width(
        &self,
        app: &App,
        layout: Option<&DetailsLayout>,
        place: usize,
    ) -> usize {
        let Some(layout) = layout else {
            return CELL_WIDTH;
        };
        let Some(track) = Self::track_at(app, place) else {
            return CELL_WIDTH;
        };
        if Self::shows_details(app) {
            let shown = Self::tracks(app)
                .iter()
                .position(|name| *name == track)
                .unwrap_or(0);
            return layout.track_widths[shown];
        }
        match &self.opened {
            Some(CellPlace::Track(name)) if *name == track => layout
                .cell_widths
                .get(&CellPlace::Track(name.clone()))
                .copied()
                .unwrap_or(CELL_WIDTH),
            Some(CellPlace::Clip(index, name)) if *name == track => layout
                .cell_widths
                .get(&CellPlace::Clip(*index, name.clone()))
                .copied()
                .unwrap_or(CELL_WIDTH),
            _ => CELL_WIDTH,
        }
    }

    pub(super) fn header_lines(&self, app: &App, layout: Option<&DetailsLayout>) -> usize {
        let Some(layout) = layout else {
            return HEADER_LINES;
        };
        if Self::shows_details(app) {
            return HEADER_LINES + layout.header_extra_lines;
        }
        if let Some(CellPlace::Track(name)) = &self.opened {
            if let Some(place) = Self::tracks(app).iter().position(|track| track == name) {
                return HEADER_LINES + layout.track_details[place].len();
            }
        }
        HEADER_LINES
    }

    pub(super) fn scene_lines(
        &self,
        app: &App,
        layout: Option<&DetailsLayout>,
        index: usize,
    ) -> usize {
        let Some(layout) = layout else {
            return SCENE_LINES;
        };
        if Self::shows_details(app) {
            return SCENE_LINES + layout.scene_extra_lines[index];
        }
        match &self.opened {
            Some(CellPlace::Scene(opened)) if *opened == index => {
                SCENE_LINES + layout.scene_details[index].len()
            }
            Some(CellPlace::Clip(opened, track)) if *opened == index => {
                SCENE_LINES
                    + layout
                        .clip_details
                        .get(&(index, track.clone()))
                        .map_or(0, Vec::len)
            }
            _ => SCENE_LINES,
        }
    }

    /// The lines a run of scenes takes, one after another.
    fn lines_of_scenes(
        &self,
        app: &App,
        layout: Option<&DetailsLayout>,
        scenes: Range<usize>,
    ) -> usize {
        let mut lines = 0;
        for index in scenes {
            lines += self.scene_lines(app, layout, index);
        }
        lines
    }

    /// The cells a run of tracks takes, one beside another.
    fn columns_of_tracks(
        &self,
        app: &App,
        layout: Option<&DetailsLayout>,
        tracks: Range<usize>,
    ) -> usize {
        let mut columns = 0;
        for place in tracks {
            columns += self.track_width(app, layout, place) + COLUMN_EXTRA;
        }
        columns
    }

    pub(super) fn cell_column(
        &self,
        app: &App,
        layout: Option<&DetailsLayout>,
        place: usize,
    ) -> usize {
        SCENE_WIDTH + self.columns_of_tracks(app, layout, self.left..place)
    }

    /// Settle the first track shown so that the cursor's column fits, and as few columns as can be are left empty at the
    /// right.
    pub(super) fn scroll_tracks(
        &mut self,
        app: &App,
        layout: Option<&DetailsLayout>,
        width: usize,
    ) {
        let total = Self::places(app).len();
        self.left = match layout {
            Some(_) => self.first_detailed_track(app, layout, width),
            None => self.first_plain_track(total, Self::plain_columns(width)),
        };
    }

    /// The track the cursor's column is of, where it is on a track's.
    fn cursor_track_place(&self) -> Option<usize> {
        self.in_a_track_column().then(|| self.track_place())
    }

    /// The first track shown where tracks are drawn with their details, each as wide as its own.
    fn first_detailed_track(
        &self,
        app: &App,
        layout: Option<&DetailsLayout>,
        width: usize,
    ) -> usize {
        let window = SizedWindow {
            count: Self::places(app).len(),
            room: tracks_room(width),
            size_of: &|tracks| self.columns_of_tracks(app, layout, tracks),
        };
        window.filled_to_end(window.first_visible(self.left, self.cursor_track_place()))
    }

    /// The first track shown where every track is a plain cell, a count of them fitting.
    fn first_plain_track(&self, total: usize, count: usize) -> usize {
        let window = Window {
            count: total,
            room: count,
            start: self.left,
            important: self.cursor_track_place().unwrap_or(self.left),
        };
        window.first_visible(Follow::LeastScroll)
    }

    /// How many columns of plain cells fit beside the scene names.
    fn plain_columns(width: usize) -> usize {
        (tracks_room(width) / (CELL_WIDTH + COLUMN_EXTRA)).max(1)
    }

    /// The tracks shown, from the first the scroll settled on to the last that fits.
    pub(super) fn visible_tracks(
        &self,
        app: &App,
        layout: Option<&DetailsLayout>,
        width: usize,
    ) -> (usize, usize) {
        let total = Self::places(app).len();
        let left = self.left;
        if layout.is_none() {
            return (left, (left + Self::plain_columns(width)).min(total));
        }
        let window = SizedWindow {
            count: total,
            room: tracks_room(width),
            size_of: &|tracks| self.columns_of_tracks(app, layout, tracks),
        };
        let shown = window.shown_from(left);
        (shown.start, shown.end)
    }

    /// Settle the first scene shown so that the cursor's row fits.
    pub(super) fn scroll_scenes(
        &mut self,
        app: &App,
        layout: Option<&DetailsLayout>,
        height: usize,
    ) {
        let window = SizedWindow {
            count: Self::scene_count(app) as usize,
            room: height.saturating_sub(self.header_lines(app, layout)),
            size_of: &|scenes| self.lines_of_scenes(app, layout, scenes),
        };
        let cursor_scene = self.row.max(0) as usize;
        self.top = window.first_visible(self.top, Some(cursor_scene));
    }

    /// The scenes shown, from the first the scroll settled on to the last that fits.
    pub(super) fn visible_scenes(
        &self,
        app: &App,
        layout: Option<&DetailsLayout>,
        height: usize,
    ) -> Range<usize> {
        let window = SizedWindow {
            count: Self::scene_count(app) as usize,
            room: height.saturating_sub(self.header_lines(app, layout)),
            size_of: &|scenes| self.lines_of_scenes(app, layout, scenes),
        };
        window.shown_from(self.top)
    }
}
