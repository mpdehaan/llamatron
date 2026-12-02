// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Arrange's drawing, as pieces the Arrange grid widget draws: each scene's row, the details under the headings and
//! the clips, the rules between, and the frame of the cursor's cell. The headings are in `headings.rs` and a clip's
//! cell in `clip_cells.rs`.

use llamatron_strings::{legends, marks};

use super::visualizer::PageRoom;
use super::{
    ArrangePage, GridDrawing, Place, BAR_LINE, FRAME_ROOM, LINES_UNDER_A_SCENE,
    LINES_UNDER_THE_NAMES, SCENE_FRAME_RIGHT, SCENE_WIDTH,
};
use crate::music::lengths::Lengths;
use crate::page_core::app::App;
use crate::pages::arrange::arrange_page::clip_cells::ClipAt;
use crate::pages::arrange::details::DetailLine;
use crate::screen::drawing::{fit_aligned, Align, Style};
use crate::screen::text::Text;
use crate::screen::themes::text_style;
use crate::widgets::grids::arrange_grid::{ArrangeGrid, CellFrame, Kind, Piece};
use crate::widgets::map::Map;
use crate::widgets::Widget;

/// A cell's lines of details as drawn: the lines, the column they start at, whether the cursor is on the cell, which
/// brackets the picked line, and the room each is cut to, where they have one.
#[derive(Clone, Copy)]
pub(super) struct DetailsDrawn<'a> {
    pub(super) details: &'a [DetailLine],
    pub(super) column: usize,
    pub(super) cursor_here: bool,
    pub(super) room: Option<usize>,
}

/// The `+` and `add` an empty cell under the cursor shows, ENTER adding a clip there.
fn draw_add_mark(lines: &mut [Vec<Piece>], column: usize, width: usize) {
    lines[1].push(Piece::Text {
        column,
        text: fit_aligned(marks::MSG_ADD_ROW_MARK, width, Align::Center),
        kind: Kind::Plain,
    });
    lines[BAR_LINE].push(Piece::Text {
        column,
        text: fit_aligned(legends::What::ADD, width, Align::Center),
        kind: Kind::Plain,
    });
}

impl ArrangePage {
    /// The lines between the columns in sight, down a line of the grid.
    pub(super) fn dividers(&self, grid: GridDrawing<'_>) -> Piece {
        let GridDrawing {
            app,
            layout,
            window: (first, last),
            ..
        } = grid;
        let mut columns = Vec::new();
        for place in first + 1..=last {
            columns.push(self.cell_column(app, layout, place));
        }
        Piece::Dividers {
            double_at: SCENE_WIDTH,
            columns,
            drums_at: self.drums_column(grid),
            faint: false,
        }
    }

    /// The rule under the headings, in the frame's green, or under a scene.
    pub(super) fn grid_rule(&self, grid: GridDrawing<'_>, framing: bool) -> Piece {
        let GridDrawing {
            app,
            layout,
            window: (first, last),
            ..
        } = grid;
        let mut crosses = Vec::new();
        for place in first + 1..last {
            crosses.push(self.cell_column(app, layout, place));
        }
        Piece::Rule {
            end: self.cell_column(app, layout, last),
            double_at: SCENE_WIDTH,
            crosses,
            drums_at: self.drums_column(grid),
            framing,
        }
    }

    /// Where the double line between the main tracks and the drum tracks falls, the left of the first drum column, when it
    /// is on screen.
    fn drums_column(&self, grid: GridDrawing<'_>) -> Option<usize> {
        let (first, last) = grid.window;
        let place = Self::drum_start(grid.app);
        let in_sight = first < place && place <= last;
        in_sight.then(|| self.cell_column(grid.app, grid.layout, place))
    }

    /// Lay a cell's lines of details from its column, each cut to its room when given, the picked one in brackets where
    /// the cursor is on the cell.
    pub(super) fn draw_details(
        &self,
        app: &App,
        lines: &mut [Vec<Piece>],
        drawn: DetailsDrawn<'_>,
    ) {
        let DetailsDrawn {
            details,
            column,
            cursor_here,
            room,
        } = drawn;
        let picked = if cursor_here {
            self.picked_line(app)
        } else {
            None
        };
        for (place, (line, detail)) in lines.iter_mut().zip(details).enumerate() {
            let style = detail
                .color()
                .map_or_else(|| detail.kind.style().to_string(), text_style);
            line.push(Piece::Detail {
                column,
                text: detail.text.clone(),
                style,
                picked: picked == Some(place),
                room,
            });
        }
    }

    /// A scene's lines: the dividers, the rule under it, its heading, and each track's clip, or the + mark where the
    /// cursor stands on an empty cell.
    fn draw_scene(&self, grid: GridDrawing<'_>, lines: &mut [Vec<Piece>], index: usize) {
        let GridDrawing {
            app,
            layout,
            window: (first, last),
            ..
        } = grid;
        let places = Self::places(app);
        let count = lines.len();
        let dividers = self.dividers(grid);
        for line in lines[..count - 1].iter_mut() {
            line.push(dividers.clone());
        }
        let framing = false;
        lines[count - 1].push(self.grid_rule(grid, framing));
        self.draw_scene_heading(grid, lines, index);
        for (place, held) in places.iter().enumerate().take(last).skip(first) {
            // A + column holds nothing under the header.
            let Place::Track(track) = held else { continue };
            match Self::clip(app, index, track) {
                Some(clip) => {
                    let at = ClipAt {
                        index,
                        place,
                        track,
                        clip,
                    };
                    self.draw_clip(grid, lines, at);
                }
                None if self.row == index as i64
                    && self.in_a_track_column()
                    && !self.on_header()
                    && self.track_place() == place =>
                {
                    let column = self.cell_column(app, layout, place) + FRAME_ROOM + 1;
                    draw_add_mark(lines, column, self.track_width(app, layout, place));
                }
                None => {}
            }
        }
    }

    /// The frame round the cell the cursor is on, where that cell is among the scenes and the columns in sight.
    pub(super) fn frame(
        &self,
        grid: GridDrawing<'_>,
        shown: &std::ops::Range<usize>,
    ) -> Option<CellFrame> {
        let GridDrawing { app, layout, .. } = grid;
        let (first, last) = grid.window;
        let header = self.header_lines(app, layout);
        let names = header - LINES_UNDER_THE_NAMES;
        let style = if self.picking(app) || self.cut.is_some() {
            Style::DETAILS_LOCKED
        } else {
            Style::SELECTED_EDGE
        };
        let around = |place: usize, top: usize, inside: usize| {
            let left = self.cell_column(app, layout, place) + FRAME_ROOM;
            CellFrame {
                left,
                right: left + self.track_width(app, layout, place) + 1,
                top,
                inside,
                style,
            }
        };
        if self.on_corner() {
            return Some(CellFrame {
                left: 0,
                right: SCENE_FRAME_RIGHT,
                top: 0,
                inside: names,
                style,
            });
        }
        if self.on_header() {
            let place = self.track_place();
            return (first <= place && place < last).then(|| around(place, 0, names));
        }
        let row = self.row as usize;
        if !shown.contains(&row) {
            return None;
        }
        let line = header
            + (shown.start..row)
                .map(|index| self.scene_lines(app, layout, index))
                .sum::<usize>();
        let inside = self.scene_lines(app, layout, row) - 1 - LINES_UNDER_A_SCENE;
        if self.on_scene_name() {
            return Some(CellFrame {
                left: 0,
                right: SCENE_FRAME_RIGHT,
                top: line,
                inside,
                style,
            });
        }
        Some(around(self.track_place(), line, inside))
    }

    /// The lines between the header and the status line.
    pub(super) fn body_lines(&self, app: &App, width: usize, height: usize) -> Vec<Text> {
        let lengths = Lengths::of(app.document.get_setlist(), app.document.song());
        let held = self.layout(app);
        let layout = held.as_ref();
        let window = self.visible_tracks(app, layout, width);
        let shown = self.visible_scenes(app, layout, height);
        let header = self.header_lines(app, layout);
        let scenes: usize = shown
            .clone()
            .map(|index| self.scene_lines(app, layout, index))
            .sum();
        let total = header + scenes;
        let mut lines: Vec<Vec<Piece>> = (0..total).map(|_| Vec::new()).collect();
        let grid_drawing = GridDrawing {
            app,
            layout,
            lengths: &lengths,
            window,
        };
        self.draw_header(grid_drawing, &mut lines[..header]);
        let mut start = header;
        for index in shown.clone() {
            let rows = self.scene_lines(app, layout, index);
            self.draw_scene(grid_drawing, &mut lines[start..start + rows], index);
            start += rows;
        }
        // Under a visualizer the cursor has no frame, since the clips it would box are covered.
        let frames: Vec<CellFrame> = if self.shows_visualizer() {
            Vec::new()
        } else {
            self.frame(grid_drawing, &shown).into_iter().collect()
        };
        let grid = ArrangeGrid {
            lines: &lines,
            frames: &frames,
        };
        let drawn = grid.draw(width, &mut Map::default());
        let page = PageRoom {
            header,
            width,
            height,
        };
        self.visualized(app, drawn, page)
    }
}
