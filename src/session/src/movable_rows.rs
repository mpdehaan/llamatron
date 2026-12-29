// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The rows of the page's list that a person moves, a clip's patterns or the items of a pending object's list, by their
//! places: which row is where, and which thing a drag of one moves.

use llamatron_model::pages::lists::ListRowId;
use llamatron_model::pages::page_tab::TabItemId;

use crate::carried_row::CarriedRow;
use crate::dragging::Carried;
use crate::navigation::focus::{FieldId, Focus};
use crate::navigation::open_pages::PageVisit;
use crate::set_session::SetSession;

/// Rows that move, in their order: a clip's patterns by their names, or a pending object's items by their ids.
pub(crate) enum MovableRows {
    Patterns(Vec<String>),
    Items(Vec<TabItemId>),
}

impl MovableRows {
    pub(crate) fn len(&self) -> usize {
        match self {
            MovableRows::Patterns(names) => names.len(),
            MovableRows::Items(items) => items.len(),
        }
    }

    /// The place of the row a cursor is on; none where it is on none of them.
    pub(crate) fn place(&self, cursor: &Focus) -> Option<usize> {
        match (self, cursor) {
            (MovableRows::Patterns(names), Focus::Row(row)) => {
                row.index(names.iter().map(String::as_str))
            }
            (MovableRows::Items(items), Focus::Field(FieldId::Item(id))) => {
                items.iter().position(|item| item == id)
            }
            _ => None,
        }
    }

    /// What reaches the row at a place; none past the last.
    pub(crate) fn row_at(&self, place: usize) -> Option<Focus> {
        match self {
            MovableRows::Patterns(names) => {
                ListRowId::from_index(names.iter().map(String::as_str), place).map(Focus::Row)
            }
            MovableRows::Items(items) => {
                items.get(place).map(|item| Focus::Field(FieldId::Item(item.clone())))
            }
        }
    }

    /// Put the row picked up where it is carried.
    pub(crate) fn move_carried(&mut self, carried: CarriedRow) {
        match self {
            MovableRows::Patterns(names) => carried.move_in(names),
            MovableRows::Items(items) => carried.move_in(items),
        }
    }

    /// What a drag of the row at a place moves; none past the last.
    pub(crate) fn carried(&self, place: usize) -> Option<Carried> {
        match self.row_at(place)? {
            Focus::Row(row) => Some(Carried::Row(row)),
            Focus::Field(FieldId::Item(item)) => Some(Carried::TabItem(item)),
            _ => None,
        }
    }
}

impl SetSession {
    /// The rows of the list the page on top shows that a person moves; none where it shows no such list.
    pub(crate) fn movable_rows(&self) -> Option<MovableRows> {
        if let Some((_, names)) = self.listed_patterns() {
            return Some(MovableRows::Patterns(names));
        }
        let items = self.page().movable_items(self.document.scope());
        let ids: Vec<TabItemId> = items.into_iter().map(|item| item.item).collect();
        (!ids.is_empty()).then_some(MovableRows::Items(ids))
    }

    /// The page on top.
    pub(crate) fn page(&self) -> &PageVisit {
        self.navigation.trail().top()
    }
}
