// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The row and the column of Arrange's cursor.

use crate::keys::stepping::{stepped_place, StepWay};

const ROW_SEPARATOR: char = ':';

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum GridRow {
    Header,
    Scene(usize),
}

impl GridRow {
    fn at(index: usize) -> GridRow {
        match index.checked_sub(1) {
            None => GridRow::Header,
            Some(scene) => GridRow::Scene(scene),
        }
    }

    fn index(self) -> usize {
        match self {
            GridRow::Header => 0,
            GridRow::Scene(scene) => scene + 1,
        }
    }

    pub(super) fn stepped(self, scene_count: usize, step: StepWay) -> GridRow {
        GridRow::at(stepped_place(self.index(), scene_count + 1, step))
    }

    pub(super) fn clamped(self, scene_count: usize) -> GridRow {
        GridRow::at(self.index().min(scene_count))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum GridColumn {
    SceneNames,
    Place(usize),
}

impl GridColumn {
    fn at(index: usize) -> GridColumn {
        match index.checked_sub(1) {
            None => GridColumn::SceneNames,
            Some(place) => GridColumn::Place(place),
        }
    }

    fn index(self) -> usize {
        match self {
            GridColumn::SceneNames => 0,
            GridColumn::Place(place) => place + 1,
        }
    }

    pub(super) fn stepped(self, place_count: usize, step: StepWay) -> GridColumn {
        GridColumn::at(stepped_place(self.index(), place_count + 1, step))
    }

    pub(super) fn clamped(self, place_count: usize) -> GridColumn {
        GridColumn::at(self.index().min(place_count))
    }

    pub(super) fn right(self) -> GridColumn {
        GridColumn::at(self.index() + 1)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct ArrangeGridCursor {
    pub(super) row: GridRow,
    pub(super) column: GridColumn,
}

impl ArrangeGridCursor {
    pub(super) fn on_name_of_scene(scene: usize) -> ArrangeGridCursor {
        ArrangeGridCursor { row: GridRow::Scene(scene), column: GridColumn::SceneNames }
    }

    pub(super) fn scene(self) -> Option<usize> {
        match self.row {
            GridRow::Header => None,
            GridRow::Scene(scene) => Some(scene),
        }
    }

    pub(super) fn place(self) -> Option<usize> {
        match self.column {
            GridColumn::SceneNames => None,
            GridColumn::Place(place) => Some(place),
        }
    }

    pub(super) fn to_text(self) -> String {
        format!("{}{ROW_SEPARATOR}{}", self.row.index(), self.column.index())
    }

    pub(super) fn from_text(text: &str) -> Option<ArrangeGridCursor> {
        let (row, column) = text.split_once(ROW_SEPARATOR)?;
        Some(ArrangeGridCursor {
            row: GridRow::at(row.parse().ok()?),
            column: GridColumn::at(column.parse().ok()?),
        })
    }
}
