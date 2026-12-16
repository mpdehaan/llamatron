// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A pattern's page's actions, with the tracker's keys: Next tab shows the page's next tab, after its last its first; Insert step and
//! Remove step act on the Grid tab's steps, Remove step never on the last step nor on a drum's notes, whose letters
//! take its key; Size, Munge and Load over edit the whole pattern; the others are not built yet. Chord,
//! Keyswitch, Grab, Split, Sharp or flat, Entry size and Adjust act on the piano roll alone, as the tracker's keys do
//! (Sharp or flat and Adjust the user, 2026-12-12): Adjust's `[` shortens the note under the cursor and `]` lengthens
//! it by a step, Entry size asks the entry size, Chord opens the Chord dialog on the note under the cursor (putting one
//! there first where there is none) and Keyswitch the Keyswitch dialog.

use llamatron_model::commands::command::Command;
use llamatron_model::commands::operation::Operation;
use llamatron_model::constants::tabs;
use llamatron_model::objects::pattern::munge_table::MUNGE;
use llamatron_model::objects::pattern::note_edits::{
    GRAB_NOTE, LENGTHEN_NOTE, SHORTEN_NOTE, SPLIT_NOTE,
};
use llamatron_model::objects::pattern::{INSERT_STEP, LOAD_OVER, REMOVE_STEP, SIZE};
use llamatron_session::input::key::Key;

use crate::actions::{applies_if, UiActionStanding, UiUserAction};
use crate::window::UiWindow;

pub static ACTIONS: [UiUserAction; 15] = [
    UiUserAction::new(Command::NextTab).doing(|window, _| {
        window.show_next_tab();
    }),
    UiUserAction::new(Command::InsertStep)
        .when(|window| applies_if(is_on_grid(window)))
        .keyed_when(is_on_grid)
        .doing(|window, _| window.run_on_step(&INSERT_STEP)),
    UiUserAction::new(Command::RemoveStep)
        .when(|window| applies_if(window.can_remove_step()))
        .keyed_when(is_on_grid)
        .doing(|window, _| window.run_on_step(&REMOVE_STEP)),
    UiUserAction::new(Command::Size).doing(|window, _| window.run_on_pattern(&SIZE)),
    UiUserAction::new(Command::Munge).doing(|window, _| window.run_on_pattern(&MUNGE)),
    UiUserAction::new(Command::LoadOver).doing(|window, _| window.run_on_pattern(&LOAD_OVER)),
    UiUserAction::new(Command::Chord)
        .when(on_piano_roll)
        .keyed_when(is_on_roll)
        .doing(|window, _| window.pick_chord_on_roll()),
    UiUserAction::new(Command::Keyswitch)
        .when(on_piano_roll)
        .keyed_when(is_on_roll)
        .doing(|window, _| window.pick_keyswitches_on_roll()),
    UiUserAction::new(Command::Grab)
        .when(on_piano_roll)
        .keyed_when(is_on_roll)
        .doing(|window, _| on_roll(window, &GRAB_NOTE)),
    UiUserAction::new(Command::Split)
        .when(on_piano_roll)
        .keyed_when(is_on_roll)
        .doing(|window, _| on_roll(window, &SPLIT_NOTE)),
    UiUserAction::new(Command::SharpOrFlat)
        .when(on_piano_roll)
        .keyed_when(is_on_roll)
        .doing(|window, _| window.step_sharp_or_flat()),
    UiUserAction::new(Command::EntrySize)
        .when(on_piano_roll)
        .keyed_when(is_on_roll)
        .doing(|window, _| window.ask_entry_size()),
    UiUserAction::new(Command::Adjust).when(on_piano_roll).keyed_when(is_on_roll).doing(
        |window, key| match key {
            Some(Key::Character('[')) => on_roll(window, &SHORTEN_NOTE),
            Some(Key::Character(']')) => on_roll(window, &LENGTHEN_NOTE),
            _ => {}
        },
    ),
    UiUserAction::new(Command::HearVoice)
        .when(on_kit_grid)
        .keyed_when(is_on_kit)
        .doing(|window, _| window.hear_voice()),
    UiUserAction::new(Command::OpenInstrument)
        .when(|window| applies_if(window.has_kit_instrument()))
        .keyed_when(is_on_kit)
        .doing(|window, _| window.open_kit_instrument()),
];

/// An edit of the piano roll where its cursor is.
fn on_roll(window: &mut UiWindow, operation: &'static Operation) {
    window.act_on_roll(operation);
}

/// Whether a pattern's tab is shown, whose own keys reach its actions there alone.
fn is_on_grid(window: &UiWindow) -> bool {
    window.pattern_tab() == Some(tabs::GRID)
}

fn is_on_roll(window: &UiWindow) -> bool {
    window.pattern_tab() == Some(tabs::ROLL)
}

fn is_on_kit(window: &UiWindow) -> bool {
    window.pattern_tab() == Some(tabs::KIT)
}

/// Where an action of a kit's grid applies: on the Kit tab, greyed on the others.
fn on_kit_grid(window: &UiWindow) -> UiActionStanding {
    applies_if(window.pattern_tab() == Some(tabs::KIT))
}

/// Where an action of the piano roll alone applies: on the Roll tab, greyed on the others.
fn on_piano_roll(window: &UiWindow) -> UiActionStanding {
    applies_if(window.pattern_tab() == Some(tabs::ROLL))
}
