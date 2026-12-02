// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The cursor on Arrange's grid: the row it is on, the track names or a scene, and the column, the scene names or a
//! track's place.

use crate::keys::stepping::{stepped_place, Step};

/// The colon between the row and the column of a cursor written as text.
const ROW_SEPARATOR: char = ':';

/// A row of the grid: the track names at the top, or a scene by its place in the song.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum GridRow {
    Header,
    Scene(usize),
}

impl GridRow {
    /// The row so many rows down the grid, the track names first.
    fn at(index: usize) -> GridRow {
        match index.checked_sub(1) {
            None => GridRow::Header,
            Some(scene) => GridRow::Scene(scene),
        }
    }

    /// How many rows down the grid the row is.
    fn index(self) -> usize {
        match self {
            GridRow::Header => 0,
            GridRow::Scene(scene) => scene + 1,
        }
    }

    /// The row a step above or below, inside a song of so many scenes.
    pub(super) fn stepped(self, scene_count: usize, step: Step) -> GridRow {
        GridRow::at(stepped_place(self.index(), scene_count + 1, step))
    }

    /// The row itself, or the last scene's where the song has fewer scenes.
    pub(super) fn clamped(self, scene_count: usize) -> GridRow {
        GridRow::at(self.index().min(scene_count))
    }
}

/// A column of the grid: the scene names, or the place of a track, or of a group's +, after them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum GridColumn {
    SceneNames,
    Place(usize),
}

impl GridColumn {
    /// The column so many columns across the grid, the scene names first.
    fn at(index: usize) -> GridColumn {
        match index.checked_sub(1) {
            None => GridColumn::SceneNames,
            Some(place) => GridColumn::Place(place),
        }
    }

    /// How many columns across the grid the column is.
    fn index(self) -> usize {
        match self {
            GridColumn::SceneNames => 0,
            GridColumn::Place(place) => place + 1,
        }
    }

    /// The column a step to the left or right, inside a grid of so many places.
    pub(super) fn stepped(self, place_count: usize, step: Step) -> GridColumn {
        GridColumn::at(stepped_place(self.index(), place_count + 1, step))
    }

    /// The column itself, or the last place's where the grid has fewer.
    pub(super) fn clamped(self, place_count: usize) -> GridColumn {
        GridColumn::at(self.index().min(place_count))
    }

    /// The column to the right, whether or not the grid reaches it yet.
    pub(super) fn right(self) -> GridColumn {
        GridColumn::at(self.index() + 1)
    }
}

/// The cell of the grid the cursor is on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct GridCursor {
    pub(super) row: GridRow,
    pub(super) column: GridColumn,
}

impl GridCursor {
    /// The cursor on a scene's name.
    pub(super) fn on_name_of_scene(scene: usize) -> GridCursor {
        GridCursor {
            row: GridRow::Scene(scene),
            column: GridColumn::SceneNames,
        }
    }

    /// The scene of the cursor's row, or None on the track names.
    pub(super) fn scene(self) -> Option<usize> {
        match self.row {
            GridRow::Header => None,
            GridRow::Scene(scene) => Some(scene),
        }
    }

    /// The place of the cursor's column, or None on the scene names.
    pub(super) fn place(self) -> Option<usize> {
        match self.column {
            GridColumn::SceneNames => None,
            GridColumn::Place(place) => Some(place),
        }
    }

    /// The cursor as the text that sends a page's cursor somewhere.
    pub(super) fn to_text(self) -> String {
        format!("{}{ROW_SEPARATOR}{}", self.row.index(), self.column.index())
    }

    /// The cursor that to_text wrote.
    pub(super) fn from_text(text: &str) -> Option<GridCursor> {
        let (row, column) = text.split_once(ROW_SEPARATOR)?;
        Some(GridCursor {
            row: GridRow::at(row.parse().ok()?),
            column: GridColumn::at(column.parse().ok()?),
        })
    }
}
