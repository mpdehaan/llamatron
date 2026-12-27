// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The window's changes made as part of a gesture, all of whose changes are one undo step, and the gesture ended as the
//! cursor leaves the place it is made on.

use llamatron_model::pages::undo_grouping::UndoGrouping;
use llamatron_session::navigation::focus::Focus;
use llamatron_session::navigation::gesture::{GestureOwner, PlaceOnPage, TypedDigits};
use llamatron_session::navigation::KeyRegion;

use crate::window::UiWindow;

impl UiWindow {
    /// Make a change as part of an owner's gesture; what the change answers.
    pub(crate) fn change_in_gesture<T>(
        &mut self,
        owner: GestureOwner,
        change: impl FnOnce(&mut UiWindow) -> T,
    ) -> T {
        self.session.resume_gesture(owner);
        let answered = change(self);
        self.session.pause_gesture();
        answered
    }

    /// Make the change of the digits typed on a place of the page so far, as part of the gesture of typing their number.
    pub(crate) fn change_by_digits(
        &mut self,
        typed: TypedDigits,
        change: impl FnOnce(&mut UiWindow),
    ) {
        let owner = self.session.note_digits(typed);
        self.change_in_gesture(owner, change);
    }

    /// Make a step of `[` or `]` on a place of the page, as part of the one undo step of those made there until the cursor
    /// leaves it.
    pub(crate) fn change_by_steps(&mut self, focus: Focus, change: impl FnOnce(&mut UiWindow)) {
        self.change_in_gesture(self.steps_owner(focus), change);
    }

    /// Whose the gesture of the steps of `[` and `]` on a place of the page is.
    pub(crate) fn steps_owner(&self, focus: Focus) -> GestureOwner {
        GestureOwner::Steps(self.gesture_place(focus))
    }

    /// A place of the page as a gesture is made on it, a note of the piano roll being one place on all of its steps.
    fn gesture_place(&self, focus: Focus) -> PlaceOnPage {
        let shown = self.shown_pattern().filter(|_| focus == Focus::GridCell);
        let place = self.session.navigation.trail().top().place_at(focus);
        match shown {
            Some(shown) => {
                place.with_pattern_cell(shown.page(&self.session.document).stepped_cell())
            }
            None => place,
        }
    }

    /// Change the cell under the cursor of a pattern's drawing or of a setting's own editor, in the undo step that the
    /// change belongs to; any change but a digit typed ends the number being typed.
    pub(crate) fn change_cell(
        &mut self,
        grouping: UndoGrouping,
        change: impl FnOnce(&mut UiWindow),
    ) {
        if let UndoGrouping::Digits(text) = grouping {
            return self.change_by_digits(TypedDigits::on(Focus::GridCell, text), change);
        }
        self.session.navigation.trail_mut().top_mut().typed = None;
        if grouping == UndoGrouping::Steps {
            self.change_by_steps(Focus::GridCell, change);
        } else {
            change(self);
        }
    }

    /// End the gesture going on where the cursor has left the place it is made on: for another place, cell, note, page or
    /// region.
    pub(crate) fn end_gesture_left(&mut self) {
        let Some(place) = self.session.gesture_owner().and_then(GestureOwner::place) else {
            return;
        };
        let cursor = self.page_cursor_place().map(|focus| self.gesture_place(focus));
        let is_on_page = self.session.navigation.region() == KeyRegion::Page;
        if !is_on_page || cursor.as_ref() != Some(place) {
            self.session.end_gesture();
        }
    }
}
