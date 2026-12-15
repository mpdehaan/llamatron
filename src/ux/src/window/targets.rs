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

/// The ranges of target numbers, in the order of their first numbers; each ends where the next starts. A page's own
/// targets count up from 1.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UiTargetRange {
    Page,
    SidebarModes,
    SidebarFilter,
    StressTable,
    KeysList,
    HelpTabs,
    HelpAbout,
    ChordDrawing,
    KeyswitchDrawing,
    TextBox,
    DialogLines,
    SidebarRows,
    PickerRows,
}

/// Each range's first number, in the ranges' order.
const FIRSTS: [u32; 13] =
    [1, 900, 929, 5000, 7000, 7900, 8500, 8680, 8681, 8690, 8700, 20000, 21000];

impl UiTargetRange {
    /// The range's first number.
    pub const fn first(self) -> u32 {
        FIRSTS[self as usize]
    }
}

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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_range_of_target_numbers_starts_past_the_one_before_so_that_no_two_overlap() {
        assert_eq!(
            UiTargetRange::PickerRows as usize + 1,
            FIRSTS.len(),
            "each range has its first number"
        );
        let is_ascending = FIRSTS.is_sorted_by(|earlier, later| earlier < later);
        assert!(is_ascending, "the ranges {FIRSTS:?} are out of order");
    }
}
