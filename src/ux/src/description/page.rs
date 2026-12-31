// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The page region: one of the three looks.

use llamatron_model::commands::bars::{Bar, PAGE_BUTTONS};
use llamatron_session::navigation::focus::Focus;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::description::arrange::UiArrangeDescription;
use crate::description::details::UiDetailsDescription;
use crate::description::list::UiListDescription;
use crate::description::window::UiCursorRegion;
use crate::window::targets::{UiTargetId, UiTargetTable};

/// Where the page's cursor stands, sent alone where only the cursor moved since the page was last described, so that
/// the page puts it on the page it shows without the page sent again.
#[derive(Serialize, TS, Clone, Copy, Debug, PartialEq)]
pub struct UiPageCursor {
    pub target: Option<UiTargetId>,
}

/// What the page region shows, in one of the three looks.
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq)]
#[serde(tag = "look", deny_unknown_fields)]
pub enum UiPageDescription {
    Details(Box<UiDetailsDescription>),
    List(UiListDescription),
    Arrange(Box<UiArrangeDescription>),
}

impl UiPageDescription {
    /// Every target of the page with the place it stands for, in the page's order.
    pub fn places(&self) -> Vec<(UiTargetId, Focus)> {
        match self {
            UiPageDescription::Details(details) => details.places(),
            UiPageDescription::List(list) => list.places(),
            UiPageDescription::Arrange(arrange) => arrange.places(),
        }
    }

    /// The target the cursor is on.
    pub fn cursor(&self) -> Option<UiTargetId> {
        match self {
            UiPageDescription::Details(details) => details.cursor,
            UiPageDescription::List(list) => list.cursor,
            UiPageDescription::Arrange(arrange) => arrange.cursor,
        }
    }

    /// The bars of buttons under the page: a details page's own, or every page's.
    pub fn bars(&self) -> &'static [&'static Bar] {
        match self {
            UiPageDescription::Details(details) => details.bars,
            UiPageDescription::List(_) | UiPageDescription::Arrange(_) => &PAGE_BUTTONS,
        }
    }

    /// What the cursor is on.
    pub fn cursor_place(&self) -> Option<Focus> {
        UiTargetTable::of(self.places()).place(self.cursor()?).cloned()
    }

    /// Where the cursor is as the page opens: on the drawing over its fields that has one, such as a chord's lists; else on
    /// the tab shown, so that the arrows go along the tabs first, on a page with tabs; else on its first field, the first
    /// row of its first column; else on the first of the buttons at its top; none on a page with none of them.
    pub fn first_place(&self) -> Option<Focus> {
        let UiPageDescription::Details(details) = self else { return None };
        if details.has_cursor_above_fields() {
            return Some(Focus::GridCell);
        }
        if let Some(name) = details.chosen_tab().and_then(|tab| tab.name) {
            return Some(Focus::Tab(name));
        }
        let mut places = details.places().into_iter().map(|(_, place)| place);
        let field = places.find(|place| matches!(place, Focus::Field(_)));
        field.or_else(|| details.tab_row_buttons.first().map(|placed| placed.place().1))
    }

    /// Put the cursor on a target.
    pub fn set_cursor(&mut self, target: Option<UiTargetId>) {
        match self {
            UiPageDescription::Details(details) => details.cursor = target,
            UiPageDescription::List(list) => list.cursor = target,
            UiPageDescription::Arrange(arrange) => arrange.cursor = target,
        }
    }
}

impl UiCursorRegion for UiPageDescription {
    type Cursor = UiPageCursor;

    fn cursor_part(&self) -> UiPageCursor {
        UiPageCursor { target: self.cursor() }
    }

    fn set_cursor_part(&mut self, cursor: UiPageCursor) {
        self.set_cursor(cursor.target);
    }
}
