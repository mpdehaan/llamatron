// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A pattern's page's actions, with the tracker's keys: Steps or piano roll shows the page's next tab; Size, Munge,
//! Reconfigure and Load over edit the whole pattern; the others are not built yet. Grab, Sharp or flat and Adjust act on the piano roll alone (Grab as the tracker's G does; the
//! others the user, 2026-12-12).

use llamatron_strings::text::window::ActionTitle;

use crate::actions::{applies_if, UiActionId, UiActionStanding, UiUserAction};
use crate::keys::chords::UiKeyChord;
use crate::looks::bespoke::pattern::UiPatternTab;
use crate::window::UiWindow;

pub static ACTIONS: [UiUserAction; 14] = [
    UiUserAction::new(
        UiActionId::StepsOrPianoRoll,
        ActionTitle::STEPS_OR_PIANO_ROLL,
        &[UiKeyChord::TAB],
    )
    .doing(|window, _| {
        window.show_next_tab();
        Vec::new()
    }),
    UiUserAction::new(UiActionId::InsertStep, ActionTitle::INSERT_STEP, &[UiKeyChord::I]),
    UiUserAction::new(UiActionId::RemoveStep, ActionTitle::REMOVE_STEP, &[UiKeyChord::D]),
    UiUserAction::new(UiActionId::Size, ActionTitle::SIZE, &[UiKeyChord::S]).doing(|window, _| {
        window.ask_size();
        Vec::new()
    }),
    UiUserAction::new(UiActionId::Munge, ActionTitle::MUNGE, &[UiKeyChord::M]).doing(
        |window, _| {
            window.ask_munge();
            Vec::new()
        },
    ),
    UiUserAction::new(UiActionId::Reconfigure, ActionTitle::RECONFIGURE, &[UiKeyChord::R]).doing(
        |window, _| {
            window.ask_reconfigure();
            Vec::new()
        },
    ),
    UiUserAction::new(UiActionId::LoadOver, ActionTitle::LOAD_OVER, &[UiKeyChord::O]).doing(
        |window, _| {
            window.ask_load_over();
            Vec::new()
        },
    ),
    UiUserAction::new(UiActionId::Chord, ActionTitle::CHORD, &[UiKeyChord::H]),
    UiUserAction::new(UiActionId::Keyswitch, ActionTitle::KEYSWITCH, &[UiKeyChord::K]),
    UiUserAction::new(UiActionId::Grab, ActionTitle::GRAB, &[UiKeyChord::G]).when(on_piano_roll),
    UiUserAction::new(UiActionId::Split, ActionTitle::SPLIT, &[UiKeyChord::X]),
    UiUserAction::new(UiActionId::SharpOrFlat, ActionTitle::SHARP_OR_FLAT, &[UiKeyChord::PERIOD])
        .when(on_piano_roll),
    UiUserAction::new(UiActionId::EntrySize, ActionTitle::ENTRY_SIZE, &[UiKeyChord::E]),
    UiUserAction::new(
        UiActionId::Adjust,
        ActionTitle::ADJUST,
        &[UiKeyChord::LEFT_BRACKET, UiKeyChord::RIGHT_BRACKET],
    )
    .when(on_piano_roll),
];

/// Where an action of the piano roll alone applies: on the Roll tab, greyed on the others.
fn on_piano_roll(window: &UiWindow) -> UiActionStanding {
    applies_if(window.pattern_tab() == Some(UiPatternTab::Roll))
}
