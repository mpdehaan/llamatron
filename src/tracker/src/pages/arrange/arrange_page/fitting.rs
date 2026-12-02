// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! How Arrange fits its page: each track's width and each scene's lines, the tracks and scenes that show, and the
//! scroll that keeps the cursor's cell among them.

use super::{ArrangePage, CELL_WIDTH, COLUMN_EXTRA, HEADER_LINES, SCENE_LINES, SCENE_WIDTH};
use crate::page_core::app::App;
use crate::pages::arrange::details::{CellPlace, DetailsLayout};

/// A run of tracks, from one place to another, and the room of cells they are to fit.
#[derive(Clone, Copy)]
struct Tracks {
    first: usize,
    last: usize,
    room: usize,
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
        scenes: std::ops::RangeInclusive<usize>,
    ) -> usize {
        let mut lines = 0;
        for index in scenes {
            lines += self.scene_lines(app, layout, index);
        }
        lines
    }

    pub(super) fn cell_column(
        &self,
        app: &App,
        layout: Option<&DetailsLayout>,
        place: usize,
    ) -> usize {
        SCENE_WIDTH
            + (self.left..place)
                .map(|column| self.track_width(app, layout, column) + COLUMN_EXTRA)
                .sum::<usize>()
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

    /// Whether the tracks from one place to another fit a room of cells, drawn with their details.
    fn tracks_fit(&self, app: &App, layout: Option<&DetailsLayout>, tracks: Tracks) -> bool {
        let mut taken = 0;
        for column in tracks.first..=tracks.last {
            taken += self.track_width(app, layout, column) + COLUMN_EXTRA;
        }
        taken <= tracks.room
    }

    /// The first track shown where tracks are drawn with their details, each as wide as its own.
    fn first_detailed_track(
        &self,
        app: &App,
        layout: Option<&DetailsLayout>,
        width: usize,
    ) -> usize {
        let last = Self::places(app).len() - 1;
        let room = width.saturating_sub(SCENE_WIDTH + 1);
        let fit = |first: usize, last: usize| {
            let tracks = Tracks { first, last, room };
            self.tracks_fit(app, layout, tracks)
        };
        let mut left = self.left;
        if self.in_a_track_column() {
            let place = self.track_place();
            left = left.min(place);
            while left < place && !fit(left, place) {
                left += 1;
            }
        }
        left = left.min(last);
        while left > 0 && fit(left - 1, last) {
            left -= 1;
        }
        left
    }

    /// The first track shown where every track is a plain cell, a count of them fitting.
    fn first_plain_track(&self, total: usize, count: usize) -> usize {
        let mut left = self.left;
        if self.in_a_track_column() {
            let place = self.track_place();
            if place < left {
                left = place;
            } else if place >= left + count {
                left = place + 1 - count;
            }
        }
        left.min(total.saturating_sub(count))
    }

    /// How many columns of plain cells fit beside the scene names.
    fn plain_columns(width: usize) -> usize {
        ((width.saturating_sub(SCENE_WIDTH + 1)) / (CELL_WIDTH + COLUMN_EXTRA)).max(1)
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
        let room = width.saturating_sub(SCENE_WIDTH + 1);
        let mut last = left + 1;
        while last < total {
            let taken: usize = (left..=last)
                .map(|column| self.track_width(app, layout, column) + COLUMN_EXTRA)
                .sum();
            if taken > room {
                break;
            }
            last += 1;
        }
        (left, last)
    }

    /// Settle the first scene shown so that the cursor's row fits.
    pub(super) fn scroll_scenes(
        &mut self,
        app: &App,
        layout: Option<&DetailsLayout>,
        height: usize,
    ) {
        let count = Self::scene_count(app) as usize;
        let room = height.saturating_sub(self.header_lines(app, layout));
        let wanted = (self.row.max(0) as usize).min(count - 1);
        let mut top = self.top.min(wanted);
        while top < wanted && self.lines_of_scenes(app, layout, top..=wanted) > room {
            top += 1;
        }
        self.top = top;
    }

    /// The scenes shown, from the first the scroll settled on to the last that fits.
    pub(super) fn visible_scenes(
        &self,
        app: &App,
        layout: Option<&DetailsLayout>,
        height: usize,
    ) -> std::ops::Range<usize> {
        let count = Self::scene_count(app) as usize;
        let room = height.saturating_sub(self.header_lines(app, layout));
        let top = self.top;
        let mut stop = top + 1;
        while stop < count && self.lines_of_scenes(app, layout, top..=stop) <= room {
            stop += 1;
        }
        top..(stop.min(count))
    }
}
