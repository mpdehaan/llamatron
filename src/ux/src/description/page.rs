// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The page region: one of the three looks.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::description::arrange::ArrangeDescription;
use crate::description::details::DetailsDescription;
use crate::description::list::ListDescription;
use crate::window::cursor_place::CursorPlace;
use crate::window::targets::{TargetId, TargetTable};

/// What the page region shows, in one of the three looks.
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq)]
#[serde(tag = "look", deny_unknown_fields)]
pub enum PageDescription {
    Details(DetailsDescription),
    List(ListDescription),
    Arrange(ArrangeDescription),
}

impl PageDescription {
    /// Every target of the page with the place it stands for, in the page's order.
    pub fn places(&self) -> Vec<(TargetId, CursorPlace)> {
        match self {
            PageDescription::Details(details) => details.places(),
            PageDescription::List(list) => list.places(),
            PageDescription::Arrange(arrange) => arrange.places(),
        }
    }

    /// The target the cursor is on.
    pub fn cursor(&self) -> Option<TargetId> {
        match self {
            PageDescription::Details(details) => details.cursor,
            PageDescription::List(list) => list.cursor,
            PageDescription::Arrange(arrange) => arrange.cursor,
        }
    }

    /// What the cursor is on.
    pub fn cursor_place(&self) -> Option<CursorPlace> {
        TargetTable::of(self.places()).place(self.cursor()?).cloned()
    }

    /// Where the cursor stands as the page opens: on the tab shown, so that the arrows go along the tabs first, on a
    /// page with tabs; else on its first field, the first row of its first column; none on a page with neither.
    pub fn first_place(&self) -> Option<CursorPlace> {
        if let PageDescription::Details(details) = self {
            if let Some(tab) = details.chosen_tab() {
                return Some(CursorPlace::Tab(tab.title.clone()));
            }
        }
        let mut places = self.places().into_iter().map(|(_, place)| place);
        places.find(|place| matches!(place, CursorPlace::Field(_)))
    }

    /// Put the cursor on a target.
    pub fn set_cursor(&mut self, target: Option<TargetId>) {
        match self {
            PageDescription::Details(details) => details.cursor = target,
            PageDescription::List(list) => list.cursor = target,
            PageDescription::Arrange(arrange) => arrange.cursor = target,
        }
    }
}
