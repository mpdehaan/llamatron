// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Records where things were drawn on the screen.

use crate::widgets::geometry::WidgetArea;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Spot {
    pub(crate) id: usize,
    pub(crate) area: WidgetArea,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct PageRegions {
    pub(crate) header: Option<WidgetArea>,
    pub(crate) body: Option<WidgetArea>,
    pub(crate) status: Option<WidgetArea>,
    pub(crate) legend: Option<WidgetArea>,
    pub(crate) dialog: Option<WidgetArea>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Map {
    spots: Vec<Spot>,
    cursor: Option<WidgetArea>,
    place: String,
    pub(crate) regions: PageRegions,
}

impl Map {
    pub(crate) fn regions_only(&self) -> Map {
        Map { regions: self.regions, ..Map::default() }
    }

    pub(crate) fn mark_cursor(&mut self, area: WidgetArea) {
        self.cursor = Some(area);
    }

    pub(crate) fn mark_place(&mut self, kind: &str) {
        self.place = kind.to_string();
    }

    pub fn place(&self) -> &str {
        &self.place
    }

    pub fn cursor(&self) -> Option<WidgetArea> {
        self.cursor
    }

    pub(crate) fn below(&self, lines: usize) -> Map {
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

    pub(crate) fn add(&mut self, id: usize, area: WidgetArea) {
        self.spots.push(Spot { id, area });
    }

    pub(crate) fn spots(&self) -> &[Spot] {
        &self.spots
    }
}
