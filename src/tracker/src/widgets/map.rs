// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Records where things were drawn on the screen.

use crate::widgets::geometry::Area;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Spot {
    pub id: usize,
    pub area: Area,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Regions {
    pub header: Option<Area>,
    pub body: Option<Area>,
    pub status: Option<Area>,
    pub legend: Option<Area>,
    pub dialog: Option<Area>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Map {
    spots: Vec<Spot>,
    cursor: Option<Area>,
    place: String,
    pub regions: Regions,
}

impl Map {
    pub fn regions_only(&self) -> Map {
        Map {
            regions: self.regions,
            ..Map::default()
        }
    }

    pub fn mark_cursor(&mut self, area: Area) {
        self.cursor = Some(area);
    }

    pub fn mark_place(&mut self, kind: &str) {
        self.place = kind.to_string();
    }

    pub fn place(&self) -> &str {
        &self.place
    }

    pub fn cursor(&self) -> Option<Area> {
        self.cursor
    }

    pub fn below(&self, lines: usize) -> Map {
        let move_down = |area: Area| Area {
            top: area.top + lines,
            ..area
        };
        Map {
            spots: self
                .spots
                .iter()
                .map(|spot| Spot {
                    id: spot.id,
                    area: move_down(spot.area),
                })
                .collect(),
            cursor: self.cursor.map(move_down),
            place: self.place.clone(),
            regions: self.regions,
        }
    }

    pub fn add(&mut self, id: usize, area: Area) {
        self.spots.push(Spot { id, area });
    }

    pub fn area_of(&self, id: usize) -> Option<Area> {
        self.spots
            .iter()
            .find(|spot| spot.id == id)
            .map(|spot| spot.area)
    }

    pub fn spots(&self) -> &[Spot] {
        &self.spots
    }
}
