// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The sidebar's foot's actions, each belonging to some of its modes (1121 A, 1159 A and the feedback on S6): Add,
//! with the tracker's key for adding, wherever a mode's list can be added to (Scales, Patterns, Grooves, Generators);
//! the Patterns mode's Group, with the tracker's key, on a pattern's row, and Ungroup, which has no key of its own in
//! the sidebar, where Backspace deletes; and Sort, with the tracker's key, where a list can be sorted (Scales,
//! Patterns, Generators). None is built until the window holds a set.

use llamatron_strings::text::window::ActionTitle;

use crate::actions::{applies_if, present_if, ActionId, ActionStanding, UserAction};
use crate::description::sidebar::ModeId;
use crate::keys::chords::KeyChord;
use crate::window::UxWindow;

pub static ACTIONS: [UserAction; 4] = [
    UserAction::new(ActionId::Add, ActionTitle::ADD, &[KeyChord::A]).when(in_added_to),
    UserAction::new(ActionId::Group, ActionTitle::GROUP, &[KeyChord::G]).when(on_pattern),
    UserAction::new(ActionId::Ungroup, ActionTitle::UNGROUP, &[]).when(in_patterns),
    UserAction::new(ActionId::Sort, ActionTitle::SORT, &[KeyChord::S]).when(in_sorted),
];

/// The modes whose lists can be added to, and those whose lists can be sorted.
const ADDED_TO: [ModeId; 4] =
    [ModeId::Scales, ModeId::Patterns, ModeId::Grooves, ModeId::Generators];
const SORTED: [ModeId; 3] = [ModeId::Scales, ModeId::Patterns, ModeId::Generators];

/// Applying in the modes given, absent in every other.
fn in_modes(window: &UxWindow, modes: &[ModeId]) -> ActionStanding {
    let shown = window.sidebar().modes.into_iter().find(|mode| mode.is_chosen).map(|mode| mode.id);
    present_if(shown.is_some_and(|mode| modes.contains(&mode)))
}

fn in_patterns(window: &UxWindow) -> ActionStanding {
    in_modes(window, &[ModeId::Patterns])
}

fn in_added_to(window: &UxWindow) -> ActionStanding {
    in_modes(window, &ADDED_TO)
}

fn in_sorted(window: &UxWindow) -> ActionStanding {
    in_modes(window, &SORTED)
}

/// In the Patterns mode, applying where the sidebar's cursor is on a pattern's row.
fn on_pattern(window: &UxWindow) -> ActionStanding {
    match in_patterns(window) {
        ActionStanding::Applies => applies_if(window.sidebar().list.cursor.is_some()),
        absent => absent,
    }
}
