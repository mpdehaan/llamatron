// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The sidebar's modes' actions (1239), reached while the keys are on its mode icons or its list, never while text is
//! typed into its filter box, which keeps every key: a digit chooses the icon of its place in their order (1 top
//! left, two rows of four), as a click does; `[` and `]` show the mode before or after the one shown, the keys staying
//! where they are; and, on the icons, ENTER or Space chooses the icon under their cursor.

use llamatron_strings::text::window::ActionTitle;

use crate::actions::{present_if, ActionId, UserAction};
use crate::keys::chords::KeyChord;
use crate::window::engine_request::EngineRequest;
use crate::window::UxWindow;

/// Step back one mode, or on one.
const BACK_ONE: isize = -1;
const ON_ONE: isize = 1;

pub static ACTIONS: [UserAction; 4] = [
    UserAction::new(ActionId::ChooseIcon, ActionTitle::CHOOSE, &[KeyChord::ENTER, KeyChord::SPACE])
        .when(|window| present_if(window.is_on_mode_icons()))
        .doing(|window, _| window.choose_icon(window.mode_cursor())),
    UserAction::new(ActionId::ChooseMode, ActionTitle::MODE, &KeyChord::ICON_DIGITS).doing(
        |window, key| {
            let at = KeyChord::ICON_DIGITS.iter().position(|digit| Some(digit) == key);
            at.map(|at| window.choose_icon(at)).unwrap_or_default()
        },
    ),
    UserAction::new(ActionId::PreviousMode, ActionTitle::PREVIOUS_MODE, &[KeyChord::LEFT_BRACKET])
        .doing(|window, _| step_mode(window, BACK_ONE)),
    UserAction::new(ActionId::NextMode, ActionTitle::NEXT_MODE, &[KeyChord::RIGHT_BRACKET])
        .doing(|window, _| step_mode(window, ON_ONE)),
];

fn step_mode(window: &mut UxWindow, by: isize) -> Vec<EngineRequest> {
    window.step_mode(by);
    Vec::new()
}
