// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Records where things were drawn on the screen.

use crate::drawing::geometry::WidgetArea;
use crate::drawing::text::Text;

/// What a page draws: its lines, and where things are on them.
#[derive(Default)]
pub struct PageImage {
    pub lines: Vec<Text>,
    pub map: Map,
}

impl PageImage {
    pub fn unmapped(lines: Vec<Text>) -> PageImage {
        PageImage { lines, map: Map::default() }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Spot {
    pub id: usize,
    pub area: WidgetArea,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PageRegions {
    pub header: Option<WidgetArea>,
    pub body: Option<WidgetArea>,
    pub status: Option<WidgetArea>,
    pub legend: Option<WidgetArea>,
    pub dialog: Option<WidgetArea>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Map {
    spots: Vec<Spot>,
    cursor: Option<WidgetArea>,
    place: String,
    pub regions: PageRegions,
}

impl Map {
    pub fn regions_only(&self) -> Map {
        Map { regions: self.regions, ..Map::default() }
    }

    pub fn mark_cursor(&mut self, area: WidgetArea) {
        self.cursor = Some(area);
    }

    pub fn mark_place(&mut self, kind: &str) {
        self.place = kind.to_string();
    }

    pub fn place(&self) -> &str {
        &self.place
    }

    pub fn cursor(&self) -> Option<WidgetArea> {
        self.cursor
    }

    pub fn below(&self, lines: usize) -> Map {
        let move_down = |area: WidgetArea| WidgetArea { top: area.top + lines, ..area };
        Map {
            spots: self
                .spots
                .iter()
                .map(|spot| Spot { id: spot.id, area: move_down(spot.area) })
                .collect(),
            cursor: self.cursor.map(move_down),
            place: self.place.clone(),
            regions: self.regions,
        }
    }

    pub fn add(&mut self, id: usize, area: WidgetArea) {
        self.spots.push(Spot { id, area });
    }

    pub fn spots(&self) -> &[Spot] {
        &self.spots
    }
}
