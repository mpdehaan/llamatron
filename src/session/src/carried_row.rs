// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A row of a page's list whose rows move, such as a clip's Patterns or a new song's sections, picked up and carried
//! along the list by keys: the page shows it where it is, what it lists unchanged until it is dropped there, as a
//! drag drops one, or put back.

use llamatron_model::commands::outcome::Outcome;

use crate::dragging::DragPlace;
use crate::movable_rows::MovableRows;
use crate::navigation::focus::{FieldId, Focus};
use crate::navigation::KeyRegion;
use crate::set_session::SetSession;

/// A row picked up: the place it came from among the list's rows and the place it is carried to, counted from 0.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CarriedRow {
    from: usize,
    to: usize,
}

impl CarriedRow {
    /// Put the row picked up where it is carried, among the list's rows as they are without it.
    pub fn move_in<T>(self, rows: &mut [T]) {
        let to = self.to.min(rows.len().saturating_sub(1));
        if self.from >= rows.len() {
            return;
        }
        match self.from < to {
            true => rows[self.from..=to].rotate_left(1),
            false => rows[to..=self.from].rotate_right(1),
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

    /// The place of the row under the page's cursor, the keys on the page, where the page shows a list whose rows move
    /// and another row to move it past.
    fn movable_row(&self) -> Option<usize> {
        let cursor = self.page().cursor.as_ref()?;
        if self.navigation.region() != KeyRegion::Page {
            return None;
        }
        // Only a row of a list or an item of a tab moves, so that the page's lists are not worked out elsewhere.
        if !matches!(cursor, Focus::Row(_) | Focus::Field(FieldId::Item(_))) {
            return None;
        }
        let rows = self.movable_rows()?;
        rows.place(cursor).filter(|_| rows.len() > 1)
    }

    /// Pick up the row under the cursor; nothing on a row that cannot move.
    pub fn pick_up_row(&mut self) {
        let Some(from) = self.movable_row() else { return };
        self.navigation.trail_mut().top_mut().carried_row = Some(CarriedRow { from, to: from });
    }

    /// Carry the row picked up a place up or down, the cursor on it, stopping at either end of the list.
    pub fn carry_row(&mut self, by: isize) {
        let carried = self.navigation.trail().top().carried_row;
        let (Some(carried), Some(mut rows)) = (carried, self.movable_rows()) else {
            return;
        };
        let to = carried.to.checked_add_signed(by).filter(|to| *to < rows.len());
        let Some(to) = to else { return };
        let carried = CarriedRow { to, ..carried };
        rows.move_carried(carried);
        self.navigation.trail_mut().top_mut().carried_row = Some(carried);
        self.put_cursor_on_row(&rows, to);
    }

    /// The row picked up put back where it came from, the cursor on it; whether one was.
    pub(crate) fn put_back_row(&mut self) -> bool {
        let Some(carried) = self.navigation.trail_mut().top_mut().carried_row.take() else {
            return false;
        };
        if let Some(rows) = self.movable_rows() {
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
        let rows = self.movable_rows()?;
        let (carried, onto) = (rows.carried(from)?, rows.row_at(to)?);
        self.start_drag(carried);
        self.drag_over(Some(DragPlace::Page(onto)));
        self.drop_dragged()
    }

    /// The page's cursor put on the row at a place among a list's rows.
    fn put_cursor_on_row(&mut self, rows: &MovableRows, at: usize) {
        if let Some(row) = rows.row_at(at) {
            self.navigation.trail_mut().top_mut().cursor = Some(row);
        }
    }
}
