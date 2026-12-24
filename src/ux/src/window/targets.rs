// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The numbers that name what can be clicked or dragged on the page, and what each stands for.

use llamatron_session::navigation::focus::Focus;
use llamatron_strings::utils::pairs::lookup;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// A thing on the page that can be clicked or dragged. The page only sends the number back; the window's table says
/// what it stands for.
#[derive(Serialize, Deserialize, TS, Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[serde(transparent)]
pub struct UiTargetId(pub u32);

/// The ranges of target numbers, in the order of their first numbers; each ends where the next starts. A page's own
/// targets, as many as its song has clips, are the last, which has no end.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UiTargetRange {
    SidebarModes,
    SidebarFilter,
    StressTable,
    KeysList,
    DialogTabs,
    HelpAbout,
    Path,
    ChordDrawing,
    KeyswitchDrawing,
    TextBox,
    DialogLines,
    DialogFields,
    SidebarRows,
    PickerRows,
    SidebarMarks,
    Page,
}

/// Each range's first number, in the ranges' order.
const FIRSTS: [u32; 16] = [
    900, 929, 5000, 7000, 7900, 8500, 8600, 8680, 8681, 8690, 8700, 19000, 20000, 21000, 40000,
    50000,
];

impl UiTargetRange {
    /// The range's first number.
    pub const fn first(self) -> u32 {
        FIRSTS[self as usize]
    }

    /// How far into the range a target stands; none for a target of another range.
    pub fn place_of(self, target: UiTargetId) -> Option<usize> {
        let end = FIRSTS.get(self as usize + 1).copied().unwrap_or(u32::MAX);
        let at = target.0.checked_sub(self.first()).filter(|_| target.0 < end)?;
        usize::try_from(at).ok()
    }
}

/// What each target of a description stands for.
pub struct UiTargetTable {
    entries: Vec<(UiTargetId, Focus)>,
}

impl UiTargetTable {
    /// The table of a description's places.
    pub fn of(entries: Vec<(UiTargetId, Focus)>) -> UiTargetTable {
        UiTargetTable { entries }
    }

    /// Every place of the description, in its order.
    pub fn places(&self) -> impl Iterator<Item = &Focus> {
        self.entries.iter().map(|(_, place)| place)
    }

    /// The place a target stands for.
    pub fn place(&self, target: UiTargetId) -> Option<&Focus> {
        lookup(&self.entries, &target)
    }

    /// The target that stands for a place.
    pub fn target(&self, place: &Focus) -> Option<UiTargetId> {
        self.entries.iter().find(|(_, held)| held == place).map(|(id, _)| *id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_range_of_target_numbers_starts_past_the_one_before_so_that_no_two_overlap() {
        assert_eq!(
            UiTargetRange::Page as usize + 1,
            FIRSTS.len(),
            "each range has its first number"
        );
        let is_ascending = FIRSTS.is_sorted_by(|earlier, later| earlier < later);
        assert!(is_ascending, "the ranges {FIRSTS:?} are out of order");
    }
}
