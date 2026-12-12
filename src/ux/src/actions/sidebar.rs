// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The sidebar's actions, its foot's buttons, each belonging to some of its modes (1121 A, 1127 A and the feedback on
//! S6): the Set mode's New set, Save As, Load MIDI and Song wizard; New, with the tracker's key for adding, wherever a
//! mode's list can be added to (Song, Scales, Patterns, Grooves, Generators); a song's Load; the Patterns mode's Group,
//! with the tracker's key, on a pattern's row, and Ungroup, which has no key of its own in the sidebar, where Backspace
//! deletes; and Sort, with the tracker's key, where a list can be sorted (Song, Scales, Patterns, Generators). Only Load
//! is built until the window holds a set: the samples hold one song, the current one, whose Arrange it shows.

use llamatron_strings::text::labels::{PageName, MSG_SAVE_AS_BUTTON};
use llamatron_strings::text::window::ActionTitle;

use crate::actions::{applies_if, ActionId, ActionStanding, UserAction};
use crate::description::sidebar::ModeId;
use crate::keys::chords::KeyChord;
use crate::window::engine_request::EngineRequest;
use crate::window::UxWindow;

pub static ACTIONS: [UserAction; 9] = [
    UserAction::new(ActionId::NewSet, ActionTitle::NEW_SET, &[]).when(in_set),
    UserAction::new(ActionId::SaveAs, MSG_SAVE_AS_BUTTON, &[]).when(in_set),
    UserAction::new(ActionId::LoadMidi, PageName::IMPORT, &[]).when(in_set),
    UserAction::new(ActionId::SongWizard, ActionTitle::SONG_WIZARD, &[]).when(in_set),
    UserAction::new(ActionId::Add, ActionTitle::ADD, &[KeyChord::A]).when(in_added_to),
    UserAction::new(ActionId::Load, ActionTitle::LOAD, &[]).when(in_songs).doing(load_song),
    UserAction::new(ActionId::Group, ActionTitle::GROUP, &[KeyChord::G]).when(on_pattern),
    UserAction::new(ActionId::Ungroup, ActionTitle::UNGROUP, &[]).when(in_patterns),
    UserAction::new(ActionId::Sort, ActionTitle::SORT, &[KeyChord::S]).when(in_sorted),
];

/// The modes whose lists can be added to, and those whose lists can be sorted.
const ADDED_TO: [ModeId; 5] =
    [ModeId::Song, ModeId::Scales, ModeId::Patterns, ModeId::Grooves, ModeId::Generators];
const SORTED: [ModeId; 4] = [ModeId::Song, ModeId::Scales, ModeId::Patterns, ModeId::Generators];

/// Applying in the modes given, absent in every other.
fn in_modes(window: &UxWindow, modes: &[ModeId]) -> ActionStanding {
    let shown = window.sidebar().modes.into_iter().find(|mode| mode.is_chosen).map(|mode| mode.id);
    if shown.is_some_and(|mode| modes.contains(&mode)) {
        ActionStanding::Applies
    } else {
        ActionStanding::Absent
    }
}

fn in_set(window: &UxWindow) -> ActionStanding {
    in_modes(window, &[ModeId::Set])
}

fn in_songs(window: &UxWindow) -> ActionStanding {
    in_modes(window, &[ModeId::Song])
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

/// Make the song current and show Arrange on it, closing every page over Arrange.
fn load_song(window: &mut UxWindow) -> Vec<EngineRequest> {
    window.show_arrange();
    Vec::new()
}

/// In the Patterns mode, applying where the sidebar's cursor is on a pattern's row.
fn on_pattern(window: &UxWindow) -> ActionStanding {
    match in_patterns(window) {
        ActionStanding::Applies => applies_if(window.sidebar().list.cursor.is_some()),
        absent => absent,
    }
}
