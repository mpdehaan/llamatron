// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The sidebar's foot's actions, each belonging to some of its modes (1121 A, 1159 A and the feedback on S6): Add,
//! with the tracker's key for adding, wherever a mode's list can be added to (Scales, Patterns, Grooves, Generators);
//! and the Patterns mode's Group, with the tracker's key, on a pattern's row, which also takes a pattern out of its
//! group. The lists stand sorted by name always, so no list has a Sort.

use llamatron_model::pages::sidebar_modes::SidebarMode;
use llamatron_session::input::key::Key;
use llamatron_strings::text::window::ActionTitle;

use crate::actions::{applies_if, present_if, UiActionId, UiActionStanding, UiUserAction};
use crate::window::UiWindow;

pub static ACTIONS: [UiUserAction; 2] = [
    UiUserAction::new(UiActionId::Add, ActionTitle::ADD, &[Key::Character('a')])
        .when(in_added_to)
        .doing(|window, _| window.add_to_list()),
    UiUserAction::new(UiActionId::Group, ActionTitle::GROUP, &[Key::Character('g')])
        .when(on_pattern)
        .doing(|window, _| window.group_row()),
];

/// Applying where the mode's list can be added to; absent in every other mode.
fn in_added_to(window: &UiWindow) -> UiActionStanding {
    present_if(window.shown_mode().list().is_added_to)
}

/// In the Patterns mode, applying where the sidebar's cursor is on a pattern's row.
fn on_pattern(window: &UiWindow) -> UiActionStanding {
    match window.shown_mode() {
        SidebarMode::Patterns => applies_if(window.is_on_pattern_row()),
        _ => UiActionStanding::Absent,
    }
}
