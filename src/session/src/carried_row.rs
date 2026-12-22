// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A row of a clip's Patterns picked up and carried along the list by keys: the page shows it where it stands, the set
//! unchanged until it is dropped there, as a drag drops one, or put back.

use llamatron_model::commands::outcome::Outcome;
use llamatron_model::pages::lists::ListRowId;

use crate::dragging::{Carried, DragPlace};
use crate::navigation::focus::Focus;
use crate::navigation::KeyRegion;
use crate::set_session::SetSession;

/// A row picked up: the place it came from among the list's rows and the place it is carried to, counted from 0.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CarriedRow {
    from: usize,
    to: usize,
}

impl CarriedRow {
    /// Put the row picked up where it is carried, among the list's rows as the set holds them.
    pub fn move_in(self, rows: &mut Vec<String>) {
        if self.from < rows.len() {
            let row = rows.remove(self.from);
            rows.insert(self.to.min(rows.len()), row);
        }
    }
}

impl SetSession {
    /// Whether a row of the page on top is picked up.
    pub fn is_carrying_row(&self) -> bool {
        self.navigation.trail().top().carried_row.is_some()
    }

    /// Whether the cursor is on a row that can be picked up.
    pub fn is_on_movable_row(&self) -> bool {
        !self.is_carrying_row() && self.movable_row().is_some()
    }

    /// The place of the row under the page's cursor, the keys on the page, where the page shows a clip's Patterns and
    /// another row to move it past.
    fn movable_row(&self) -> Option<usize> {
        let Some(Focus::Row(row)) = &self.navigation.trail().top().cursor else { return None };
        if self.navigation.region() != KeyRegion::Page {
            return None;
        }
        let (_, names) = self.listed_patterns()?;
        row.index(names.iter().map(String::as_str)).filter(|_| names.len() > 1)
    }

    /// Pick up the row under the cursor; nothing on a row that cannot move.
    pub fn pick_up_row(&mut self) {
        let Some(from) = self.movable_row() else { return };
        self.navigation.trail_mut().top_mut().carried_row = Some(CarriedRow { from, to: from });
    }

    /// Carry the row picked up a place up or down, the cursor on it, stopping at either end of the list.
    pub fn carry_row(&mut self, by: isize) {
        let carried = self.navigation.trail().top().carried_row;
        let (Some(carried), Some((_, mut rows))) = (carried, self.listed_patterns()) else {
            return;
        };
        let to = carried.to.checked_add_signed(by).filter(|to| *to < rows.len());
        let Some(to) = to else { return };
        let carried = CarriedRow { to, ..carried };
        carried.move_in(&mut rows);
        self.navigation.trail_mut().top_mut().carried_row = Some(carried);
        self.put_cursor_on_row(&rows, to);
    }

    /// The row picked up put back where it came from, the cursor on it; whether one was.
    pub(crate) fn put_back_row(&mut self) -> bool {
        let Some(carried) = self.navigation.trail_mut().top_mut().carried_row.take() else {
            return false;
        };
        if let Some((_, rows)) = self.listed_patterns() {
            self.put_cursor_on_row(&rows, carried.from);
        }
        true
    }

    /// The row picked up dropped where it is carried, as a drag of it to the row there drops it, one undo step; what the
    /// change asks of the window next, none where none was picked up or it stands where it came from.
    pub fn drop_row(&mut self) -> Option<Outcome> {
        let CarriedRow { from, to } = self.navigation.trail_mut().top_mut().carried_row.take()?;
        if from == to {
            return None;
        }
        let (_, rows) = self.listed_patterns()?;
        let row_at = |at| ListRowId::from_index(rows.iter().map(String::as_str), at);
        let (row, onto) = (row_at(from)?, row_at(to)?);
        self.start_drag(Carried::Row(row));
        self.drag_over(Some(DragPlace::Page(Focus::Row(onto))));
        self.drop_dragged()
    }

    /// The page's cursor put on the row at a place among a list's rows.
    fn put_cursor_on_row(&mut self, rows: &[String], at: usize) {
        if let Some(row) = ListRowId::from_index(rows.iter().map(String::as_str), at) {
            self.navigation.trail_mut().top_mut().cursor = Some(Focus::Row(row));
        }
    }
}
