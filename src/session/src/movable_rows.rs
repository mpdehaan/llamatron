// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The rows of a clip's Patterns, which a person moves, by their places: which row is where, and which thing a drag of
//! one moves.

use llamatron_model::pages::lists::ListRowId;

use crate::carried_row::CarriedRow;
use crate::dragging::Carried;
use crate::navigation::focus::Focus;
use crate::navigation::open_pages::PageVisit;
use crate::set_session::SetSession;

/// Rows that move, in their order: a clip's patterns by their names.
pub(crate) struct MovableRows(Vec<String>);

impl MovableRows {
    pub(crate) fn len(&self) -> usize {
        self.0.len()
    }

    /// The place of the row a cursor is on; none where it is on none of them.
    pub(crate) fn place(&self, cursor: &Focus) -> Option<usize> {
        let Focus::Row(row) = cursor else { return None };
        row.index(self.0.iter().map(String::as_str))
    }

    /// What reaches the row at a place; none past the last.
    pub(crate) fn row_at(&self, place: usize) -> Option<ListRowId> {
        ListRowId::from_index(self.0.iter().map(String::as_str), place)
    }

    /// Put the row picked up where it is carried.
    pub(crate) fn move_carried(&mut self, carried: CarriedRow) {
        carried.move_in(&mut self.0);
    }

    /// What a drag of the row at a place moves; none past the last.
    pub(crate) fn carried(&self, place: usize) -> Option<Carried> {
        self.row_at(place).map(Carried::Row)
    }
}

impl SetSession {
    /// The rows of the list the page on top shows that a person moves; none where it shows no such list.
    pub(crate) fn movable_rows(&self) -> Option<MovableRows> {
        self.listed_patterns().map(|(_, names)| MovableRows(names))
    }

    /// The page on top.
    pub(crate) fn page(&self) -> &PageVisit {
        self.navigation.trail().top()
    }
}
