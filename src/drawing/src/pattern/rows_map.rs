// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The map of a grid's rows beside it: every row small, those with a note marked, the octaves named where there is
//! room, and the rows on screen.

use std::ops::Range;

use crate::drawn::{Dot, DotArea, Primitive, Role, RowName, RowsMap, DOTS_ACROSS, DOTS_DOWN};
use crate::pattern::small_map::SmallMap;
use crate::pattern_grid::{column_middle, StepColumns};
use crate::text::cell_width;

/// A map's measures across, in dots.
#[derive(Clone, Copy)]
struct MapAcross {
    gap: u32,
    width: u32,
    band_margin: u32,
}

const WIDE: MapAcross = MapAcross { gap: 5, width: 17, band_margin: 2 };
/// Narrow enough for the margin at the right of a drawing that takes all of its room.
const NARROW: MapAcross = MapAcross { gap: 2, width: 5, band_margin: 1 };
/// The dots between a wide map and its names, as `--map-name-gap` in the page's style sheet.
const NAME_GAP: u32 = 3;
const BAND_INSET: u32 = 1;
/// The names one over another that fit beside a line of the drawing.
const NAMES_A_LINE: usize = 2;

/// Its rows are counted from the top; `octaves` are those that end an octave, with its name.
pub struct MappedRows {
    pub on_screen: Range<usize>,
    pub count: usize,
    pub with_notes: Vec<usize>,
    pub octaves: Vec<(usize, String)>,
}

impl MappedRows {
    /// The map beside a grid whose first row is on the line `top` of its drawing.
    pub fn map(&self, columns: &StepColumns<'_>, top: u32, room_width: usize) -> RowsMap {
        let grid_right = column_middle(columns.right_column());
        let room = (room_width as u32 * DOTS_ACROSS).saturating_sub(grid_right);
        let names = self.octaves.iter().map(|(row, name)| RowName {
            row: *row as u32,
            name: name.clone(),
        });
        let (across, names) =
            if self.has_room_for_names(room) { (WIDE, names.collect()) } else { (NARROW, vec![]) };
        RowsMap {
            first: self.on_screen.start as u32,
            shown: self.on_screen.len() as u32,
            count: self.count as u32,
            top: top * DOTS_DOWN,
            bottom: (top + self.on_screen.len() as u32) * DOTS_DOWN,
            left: grid_right + across.gap,
            width: across.width,
            shapes: self.shapes(across),
            names,
        }
    }

    fn has_room_for_names(&self, dots_across: u32) -> bool {
        let widest = self.octaves.iter().map(|(_, name)| cell_width(name)).max().unwrap_or(0);
        let across = WIDE.gap + WIDE.width + NAME_GAP + widest as u32 * DOTS_ACROSS;
        across <= dots_across && self.octaves.len() <= self.on_screen.len() * NAMES_A_LINE
    }

    /// In dots of the map's own, a line of the drawing to a row, which the page makes as tall as the rows on screen.
    fn shapes(&self, MapAcross { width, band_margin, .. }: MapAcross) -> Vec<Primitive> {
        let area = |rows: Range<usize>| DotArea {
            left: 0,
            top: rows.start as u32 * DOTS_DOWN,
            width,
            height: rows.len() as u32 * DOTS_DOWN,
        };
        let band = |row: &usize| {
            let row = area(*row..row + 1);
            let area = DotArea {
                left: band_margin,
                top: row.top + BAND_INSET,
                width: width - 2 * band_margin,
                height: row.height - 2 * BAND_INSET,
            };
            Primitive::Box { area, role: Role::Note }
        };
        let line = |(row, _): &(usize, String)| {
            let y = (*row as u32 + 1) * DOTS_DOWN;
            (Dot { x: 0, y }, Dot { x: width, y })
        };
        let map = SmallMap {
            whole: area(0..self.count),
            on_screen: area(self.on_screen.clone()),
            lines: self.octaves.iter().map(line).collect(),
            notes: self.with_notes.iter().map(band).collect(),
        };
        map.into_shapes()
    }
}
