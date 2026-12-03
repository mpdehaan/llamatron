// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Sizes Arrange's columns and rows, and scrolls them to show the cursor.

use std::ops::Range;

use super::{ArrangePage, CELL_WIDTH, COLUMN_EXTRA, HEADER_LINES, SCENE_LINES, SCENE_WIDTH};
use crate::page_core::app::App;
use crate::pages::arrange::details::{CellPlace, DetailsLayout};
use crate::widgets::viewport::{ScrollingList, VariableSizeList};

fn tracks_width(width: usize) -> usize {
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

    fn first_detailed_track(
        &self,
        app: &App,
        layout: Option<&DetailsLayout>,
        width: usize,
    ) -> usize {
        let window = VariableSizeList {
            item_count: Self::places(app).len(),
            visible_size: tracks_width(width),
            size_of: &|tracks| self.columns_of_tracks(app, layout, tracks),
        };
        window.fill_empty_space(window.scroll_to_cursor(self.left, self.cursor.place()))
    }

    fn first_plain_track(&self, total: usize, count: usize) -> usize {
        let window = ScrollingList {
            item_count: total,
            visible_count: count,
            previous_first: self.left,
            cursor: self.cursor.place().unwrap_or(self.left),
        };
        window.visible_items().start
    }

    fn plain_columns(width: usize) -> usize {
        (tracks_width(width) / (CELL_WIDTH + COLUMN_EXTRA)).max(1)
    }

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
        let window = VariableSizeList {
            item_count: total,
            visible_size: tracks_width(width),
            size_of: &|tracks| self.columns_of_tracks(app, layout, tracks),
        };
        let shown = window.visible_items(left);
        (shown.start, shown.end)
    }

    pub(super) fn scroll_scenes(
        &mut self,
        app: &App,
        layout: Option<&DetailsLayout>,
        height: usize,
    ) {
        let window = VariableSizeList {
            item_count: Self::scene_count(app),
            visible_size: height.saturating_sub(self.header_lines(app, layout)),
            size_of: &|scenes| self.lines_of_scenes(app, layout, scenes),
        };
        self.top = window.scroll_to_cursor(self.top, Some(self.scene_index()));
    }

    pub(super) fn visible_scenes(
        &self,
        app: &App,
        layout: Option<&DetailsLayout>,
        height: usize,
    ) -> Range<usize> {
        let window = VariableSizeList {
            item_count: Self::scene_count(app),
            visible_size: height.saturating_sub(self.header_lines(app, layout)),
            size_of: &|scenes| self.lines_of_scenes(app, layout, scenes),
        };
        window.visible_items(self.top)
    }
}
