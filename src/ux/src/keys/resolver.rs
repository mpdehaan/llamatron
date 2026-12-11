// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What a key does where the person is: the first action of the table, in its order, that the key presses, that the
//! keys reach where they go now, and that applies there, as the tracker's key tables match a key.

use crate::actions::{ActionStanding, UserAction};
use crate::window::UxWindow;

/// The action a key, by the tracker's name, does here; none where no action takes it.
pub fn action_for(window: &UxWindow, key: &str) -> Option<&'static UserAction> {
    UserAction::all().find(|action| {
        action.is_pressed_by(key)
            && action.is_reached(window)
            && action.standing(window) == ActionStanding::Applies
    })
}
