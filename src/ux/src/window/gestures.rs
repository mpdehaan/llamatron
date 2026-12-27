// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The window's changes made as part of a gesture, all of whose changes are one undo step, and the gesture ended as the
//! cursor leaves the place it is made on.

use llamatron_session::navigation::focus::Focus;
use llamatron_session::navigation::gesture::{GestureOwner, TypedDigits};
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

    /// Change the cell under the cursor of a pattern's drawing or of a setting's own editor, by the digits typed on it
    /// so far where a key types some; any other change ends the number being typed.
    pub(crate) fn change_cell(
        &mut self,
        typed: Option<String>,
        change: impl FnOnce(&mut UiWindow),
    ) {
        match typed {
            Some(text) => self.change_by_digits(TypedDigits::on(Focus::GridCell, text), change),
            None => {
                self.session.navigation.trail_mut().top_mut().typed = None;
                change(self);
            }
        }
    }

    /// End the gesture going on where the cursor has left the place it is made on: for another place, page or region.
    pub(crate) fn end_gesture_left(&mut self) {
        let Some(place) = self.session.gesture_owner().and_then(GestureOwner::place) else {
            return;
        };
        let navigation = &self.session.navigation;
        let is_there = navigation.region() == KeyRegion::Page
            && navigation.trail().top().id == place.visit
            && self.page_cursor_place().as_ref() == Some(&place.focus);
        if !is_there {
            self.session.end_gesture();
        }
    }
}
