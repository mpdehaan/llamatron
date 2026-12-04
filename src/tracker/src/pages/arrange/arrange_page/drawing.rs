// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Draws Arrange's grid.

use llamatron_strings::{legends, marks};

use super::visualizer::PageSize;
use super::{
    ArrangePage, GridDrawing, Place, BAR_LINE, FRAME_MARGIN, LINES_UNDER_A_SCENE,
    LINES_UNDER_THE_NAMES, SCENE_FRAME_RIGHT, SCENE_WIDTH,
};
use crate::music::lengths::Lengths;
use crate::page_core::app::App;
use crate::pages::arrange::arrange_page::clip_cells::ClipCell;
use crate::pages::arrange::details::DetailLine;
use crate::screen::drawing::{fit_aligned, Align, Style};
use crate::screen::text::Text;
use crate::screen::themes::text_style;
use crate::widgets::grids::arrange_grid::{AboveRule, ArrangeGrid, CellFrame, Piece, TextKind};
use crate::widgets::map::Map;
use crate::widgets::Widget;

#[derive(Clone, Copy)]
pub(super) struct DetailsDrawn<'a> {
    pub(super) details: &'a [DetailLine],
    pub(super) column: usize,
    pub(super) cursor_here: bool,
    pub(super) max_width: Option<usize>,
}

fn draw_add_mark(lines: &mut [Vec<Piece>], column: usize, width: usize) {
    lines[1].push(Piece::Text {
        column,
        text: fit_aligned(marks::MSG_ADD_ROW_MARK, width, Align::Center),
        kind: TextKind::Plain,
    });
    lines[BAR_LINE].push(Piece::Text {
        column,
        text: fit_aligned(legends::What::ADD, width, Align::Center),
        kind: TextKind::Plain,
    });
}

impl ArrangePage {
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
            scene_divider: SCENE_WIDTH,
            columns,
            drums_divider: self.drums_column(grid),
            faint: false,
        }
    }

    pub(super) fn grid_rule(&self, grid: GridDrawing<'_>, above: AboveRule) -> Piece {
        let GridDrawing {
            app,
            layout,
            window: (first, last),
            ..
        } = grid;
        let mut track_dividers = Vec::new();
        for place in first + 1..last {
            track_dividers.push(self.cell_column(app, layout, place));
        }
        Piece::Rule {
            end: self.cell_column(app, layout, last),
            scene_divider: SCENE_WIDTH,
            track_dividers,
            drums_divider: self.drums_column(grid),
            above,
        }
    }

    /// The + of a column that adds a track.
    pub(super) fn add_track_mark(&self, grid: GridDrawing<'_>, place: usize) -> Piece {
        Piece::Text {
            column: self.cell_column(grid.app, grid.layout, place) + FRAME_MARGIN + 1,
            text: marks::MSG_ADD_ROW_MARK.to_string(),
            kind: TextKind::Faint,
        }
    }

    fn drums_column(&self, grid: GridDrawing<'_>) -> Option<usize> {
        let (first, last) = grid.window;
        let place = Self::drum_start(grid.app);
        let in_sight = first < place && place <= last;
        in_sight.then(|| self.cell_column(grid.app, grid.layout, place))
    }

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
            max_width,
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
                max_width,
            });
        }
    }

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
        lines[count - 1].push(self.grid_rule(grid, AboveRule::Scene));
        self.draw_scene_heading(grid, lines, index);
        for (place, held) in places.iter().enumerate().take(last).skip(first) {
            let Place::Track(track) = held else {
                if self.on_clip_cell(index, place) {
                    lines[1].push(self.add_track_mark(grid, place));
                }
                continue;
            };
            match Self::clip(app, index, track) {
                Some(clip) => {
                    let at = ClipCell {
                        index,
                        place,
                        track,
                        clip,
                    };
                    self.draw_clip(grid, lines, at);
                }
                None if self.on_clip_cell(index, place) => {
                    let column = self.cell_column(app, layout, place) + FRAME_MARGIN + 1;
                    draw_add_mark(lines, column, self.track_width(app, layout, place));
                }
                None => {}
            }
        }
    }

    pub(super) fn frame(
        &self,
        grid: GridDrawing<'_>,
        shown: &std::ops::Range<usize>,
    ) -> Option<CellFrame> {
        let GridDrawing { app, layout, .. } = grid;
        let (first, last) = grid.window;
        let header = self.header_lines(app, layout);
        let names = header - LINES_UNDER_THE_NAMES;
        let style = if self.is_picking(app) || self.cut.is_some() {
            Style::DETAILS_LOCKED
        } else {
            Style::SELECTED_EDGE
        };
        let around = |place: usize, top: usize, inside: usize| {
            let left = self.cell_column(app, layout, place) + FRAME_MARGIN;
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
        let Some(row) = self.cursor.scene() else {
            let place = self.track_place();
            return (first <= place && place < last).then(|| around(place, 0, names));
        };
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

    pub(super) fn body_lines(&self, app: &App, width: usize, height: usize) -> Vec<Text> {
        let lengths = Lengths::estimate(app.document.setlist(), app.document.song());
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
        let page = PageSize {
            header,
            width,
            height,
        };
        self.draw_visualizer(app, drawn, page)
    }
}
