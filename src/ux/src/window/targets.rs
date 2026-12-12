// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The numbers that name what can be clicked or dragged on the page, and what each stands for.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::window::cursor_place::CursorPlace;

/// A thing on the page that can be clicked or dragged. The page only sends the number back; the window's table says
/// what it stands for.
#[derive(Serialize, Deserialize, TS, Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[serde(transparent)]
pub struct TargetId(pub u32);

/// What each target of a description stands for.
pub struct TargetTable {
    entries: Vec<(TargetId, CursorPlace)>,
}

impl TargetTable {
    /// The table of a description's places.
    pub fn of(entries: Vec<(TargetId, CursorPlace)>) -> TargetTable {
        TargetTable { entries }
    }

    /// The place a target stands for.
    pub fn place(&self, target: TargetId) -> Option<&CursorPlace> {
        self.entries.iter().find(|(id, _)| *id == target).map(|(_, place)| place)
    }

    /// The target that stands for a place.
    pub fn target(&self, place: &CursorPlace) -> Option<TargetId> {
        self.entries.iter().find(|(_, held)| held == place).map(|(id, _)| *id)
    }
}
