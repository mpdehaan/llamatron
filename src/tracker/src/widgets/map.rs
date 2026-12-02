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

/// The parts of the screen every page has, and the dialog on top of the page, each the area it was drawn in, where it
/// was drawn.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Regions {
    pub header: Option<Area>,
    pub body: Option<Area>,
    pub status: Option<Area>,
    pub legend: Option<Area>,
    pub dialog: Option<Area>,
}

/// What a layout drew where: its spots, and the area the cursor was drawn on, where a widget drew one.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Map {
    spots: Vec<Spot>,
    cursor: Option<Area>,
    /// What kind of place the cursor is on, such as a clip on Arrange or a button on a settings page, as a walk of
    /// the program tells one place on a page from another; empty where the page has one kind of place.
    place: String,
    /// The screen's parts, marked by what lays the whole screen out.
    pub regions: Regions,
}

impl Map {
    /// The map of a page a dialog stands over: its screen's parts alone, since no key reaches the page's own spots or
    /// its cursor.
    pub fn under_a_dialog(&self) -> Map {
        Map {
            regions: self.regions,
            ..Map::default()
        }
    }

    /// Mark the area a widget drew the cursor on.
    pub fn mark_cursor(&mut self, area: Area) {
        self.cursor = Some(area);
    }

    /// Mark the kind of place the cursor is on.
    pub fn mark_place(&mut self, kind: &str) {
        self.place = kind.to_string();
    }

    /// The kind of place the cursor is on, empty where nothing marked one.
    pub fn place(&self) -> &str {
        &self.place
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
            place: self.place.clone(),
            regions: self.regions,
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
