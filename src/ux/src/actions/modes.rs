// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The sidebar's modes' actions (1239), reached while the keys are on its mode icons or its list, never while text is
//! typed into its filter box, which keeps every key: `[` and `]` show the mode before or after the one shown, the keys
//! staying where they are; and, on the icons, ENTER or Space chooses the icon under their cursor. A digit choosing a
//! mode is the window's own (`window`), as it works from the page too.

use llamatron_strings::text::window::ActionTitle;

use crate::actions::{present_if, UiActionId, UiUserAction};
use crate::keys::chords::UiKeyChord;
use crate::window::engine_request::UiEngineRequest;
use crate::window::UiWindow;

/// Step back one mode, or on one.
const BACK_ONE: isize = -1;
const ON_ONE: isize = 1;

pub static ACTIONS: [UiUserAction; 3] = [
    UiUserAction::new(
        UiActionId::ChooseIcon,
        ActionTitle::CHOOSE,
        &[UiKeyChord::ENTER, UiKeyChord::SPACE],
    )
    .when(|window| present_if(window.is_on_mode_icons()))
    .doing(|window, _| window.choose_icon(window.mode_cursor())),
    UiUserAction::new(
        UiActionId::PreviousMode,
        ActionTitle::PREVIOUS_MODE,
        &[UiKeyChord::LEFT_BRACKET],
    )
    .doing(|window, _| step_mode(window, BACK_ONE)),
    UiUserAction::new(UiActionId::NextMode, ActionTitle::NEXT_MODE, &[UiKeyChord::RIGHT_BRACKET])
        .doing(|window, _| step_mode(window, ON_ONE)),
];

fn step_mode(window: &mut UiWindow, by: isize) -> Vec<UiEngineRequest> {
    window.step_mode(by);
    Vec::new()
}
