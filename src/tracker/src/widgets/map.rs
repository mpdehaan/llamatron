// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The map of what a layout drew where: each widget that takes the cursor, or that a key or a test asks after, adds its
//! spot, so that the keys and the screen reader read the map rather than anything a page kept while drawing.

use crate::widgets::geometry::Area;

/// One thing drawn: its id, which its page gives, and the area it was drawn in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Spot {
    pub id: usize,
    pub area: Area,
}

/// What a layout drew where: its spots, and the area the cursor was drawn on, where a widget drew one.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Map {
    spots: Vec<Spot>,
    cursor: Option<Area>,
}

impl Map {
    /// Mark the area a widget drew the cursor on.
    pub fn mark_cursor(&mut self, area: Area) {
        self.cursor = Some(area);
    }

    /// The area the cursor was drawn on, where a widget drew one.
    pub fn cursor(&self) -> Option<Area> {
        self.cursor
    }

    /// The map moved down by some lines, for a widget drawn below what stands above it in its page.
    pub fn below(&self, lines: usize) -> Map {
        let lowered = |area: Area| Area {
            top: area.top + lines,
            ..area
        };
        Map {
            spots: self
                .spots
                .iter()
                .map(|spot| Spot {
                    id: spot.id,
                    area: lowered(spot.area),
                })
                .collect(),
            cursor: self.cursor.map(lowered),
        }
    }

    /// Add a spot drawn.
    pub fn add(&mut self, id: usize, area: Area) {
        self.spots.push(Spot { id, area });
    }

    /// Where the thing of an id was drawn, if it was.
    pub fn area_of(&self, id: usize) -> Option<Area> {
        self.spots
            .iter()
            .find(|spot| spot.id == id)
            .map(|spot| spot.area)
    }

    /// Every spot drawn, in the order drawn.
    pub fn spots(&self) -> &[Spot] {
        &self.spots
    }
}
