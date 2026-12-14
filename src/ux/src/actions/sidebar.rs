// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The sidebar's foot's actions, each belonging to some of its modes (1121 A, 1159 A and the feedback on S6): Add,
//! with the tracker's key for adding, wherever a mode's list can be added to (Scales, Patterns, Grooves, Generators);
//! the Patterns mode's Group, with the tracker's key, on a pattern's row, and Ungroup, which has no key of its own in
//! the sidebar, where Backspace deletes, where a group of patterns is shown, the two one button of the foot, Ungroup
//! where it applies and Group everywhere else; and Sort, with the tracker's key, where the
//! set's list offers it on the row under the cursor.

use llamatron_core::editing::listing::ListActionKind;
use llamatron_strings::text::window::ActionTitle;

use crate::actions::{applies_if, present_if, UiActionId, UiActionStanding, UiUserAction};
use crate::description::sidebar::UiModeId;
use crate::keys::chords::UiKeyChord;
use crate::window::UiWindow;

pub static ACTIONS: [UiUserAction; 4] = [
    UiUserAction::new(UiActionId::Add, ActionTitle::ADD, &[UiKeyChord::A]).when(in_added_to).doing(
        |window, _| {
            window.add_to_list();
            Vec::new()
        },
    ),
    UiUserAction::new(UiActionId::Group, ActionTitle::GROUP, &[UiKeyChord::G])
        .when(on_pattern)
        .doing(|window, _| {
            window.group_row();
            Vec::new()
        }),
    UiUserAction::new(UiActionId::Ungroup, ActionTitle::UNGROUP, &[]).when(on_group).doing(
        |window, _| {
            window.ungroup_shown();
            Vec::new()
        },
    ),
    UiUserAction::new(UiActionId::Sort, ActionTitle::SORT, &[UiKeyChord::S]).when(sorts).doing(
        |window, _| {
            window.sort_list();
            Vec::new()
        },
    ),
];

/// Applying where the mode's list can be added to, while no row is carried; absent in every other mode.
fn in_added_to(window: &UiWindow) -> UiActionStanding {
    let adds = window.shown_mode().adds();
    present_if(adds && !window.is_carrying())
}

/// In a mode whose list sorts, applying where the set's list offers to sort on the row under the cursor.
fn sorts(window: &UiWindow) -> UiActionStanding {
    if window.shown_mode().adds() {
        applies_if(window.offers(ListActionKind::Sort))
    } else {
        UiActionStanding::Absent
    }
}

/// In the Patterns mode where Ungroup does not apply, applying where the sidebar's cursor is on a pattern's row.
fn on_pattern(window: &UiWindow) -> UiActionStanding {
    match window.shown_mode() {
        UiModeId::Patterns if !is_group_shown(window) => applies_if(window.is_on_pattern_row()),
        _ => UiActionStanding::Absent,
    }
}

/// In the Patterns mode, applying where its list shows a group of patterns, and absent anywhere else, where Group
/// takes its place.
fn on_group(window: &UiWindow) -> UiActionStanding {
    present_if(window.shown_mode() == UiModeId::Patterns && is_group_shown(window))
}

/// Whether the sidebar's list shows one group of patterns.
fn is_group_shown(window: &UiWindow) -> bool {
    window.shown_pattern_group().is_some()
}
