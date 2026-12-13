// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The numbers that name what can be clicked or dragged on the page, and what each stands for.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::window::cursor_place::UiCursorPlace;

/// A thing on the page that can be clicked or dragged. The page only sends the number back; the window's table says
/// what it stands for.
#[derive(Serialize, Deserialize, TS, Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[serde(transparent)]
pub struct UiTargetId(pub u32);

/// What each target of a description stands for.
pub struct UiTargetTable {
    entries: Vec<(UiTargetId, UiCursorPlace)>,
}

impl UiTargetTable {
    /// The table of a description's places.
    pub fn of(entries: Vec<(UiTargetId, UiCursorPlace)>) -> UiTargetTable {
        UiTargetTable { entries }
    }

    /// The place a target stands for.
    pub fn place(&self, target: UiTargetId) -> Option<&UiCursorPlace> {
        self.entries.iter().find(|(id, _)| *id == target).map(|(_, place)| place)
    }

    /// The target that stands for a place.
    pub fn target(&self, place: &UiCursorPlace) -> Option<UiTargetId> {
        self.entries.iter().find(|(_, held)| held == place).map(|(id, _)| *id)
    }
}
