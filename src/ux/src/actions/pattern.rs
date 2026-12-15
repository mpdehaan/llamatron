// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A pattern's page's actions, with the tracker's keys: Next tab shows the page's next tab, after its last its first; Insert step and
//! Remove step act on the Grid tab's steps, Remove step never on the last step nor on a drum's notes, whose letters
//! take its key; Size, Munge, Reconfigure and Load over edit the whole pattern; the others are not built yet. Chord,
//! Keyswitch, Grab, Split, Sharp or flat, Entry size and Adjust act on the piano roll alone, as the tracker's keys do
//! (Sharp or flat and Adjust the user, 2026-12-12): Adjust's `[` shortens the note under the cursor and `]` lengthens
//! it by a step, Entry size asks the entry size, Chord opens the Chord dialog on the note under the cursor (putting one
//! there first where there is none) and Keyswitch the Keyswitch dialog.

use llamatron_session::pattern_page::roll_edits::RollAct;
use llamatron_strings::text::window::ActionTitle;

use crate::actions::{applies_if, UiActionId, UiActionStanding, UiUserAction};
use crate::keys::chords::UiKeyChord;
use crate::looks::bespoke::pattern::UiPatternTab;
use crate::window::engine_request::UiEngineRequest;
use crate::window::UiWindow;

pub static ACTIONS: [UiUserAction; 16] = [
    UiUserAction::new(UiActionId::NextTab, ActionTitle::NEXT_TAB, &[UiKeyChord::TAB]).doing(
        |window, _| {
            window.show_next_tab();
            Vec::new()
        },
    ),
    UiUserAction::new(UiActionId::InsertStep, ActionTitle::INSERT_STEP, &[UiKeyChord::I])
        .when(|window| applies_if(is_on_grid(window)))
        .keyed_when(is_on_grid)
        .doing(|window, _| {
            window.insert_step();
            Vec::new()
        }),
    UiUserAction::new(UiActionId::RemoveStep, ActionTitle::REMOVE_STEP, &[UiKeyChord::D])
        .when(|window| applies_if(window.can_remove_step()))
        .keyed_when(is_on_grid)
        .doing(|window, _| {
            window.remove_step();
            Vec::new()
        }),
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
    UiUserAction::new(UiActionId::Chord, ActionTitle::CHORD, &[UiKeyChord::H])
        .when(on_piano_roll)
        .keyed_when(is_on_roll)
        .doing(|window, _| {
            window.pick_chord_on_roll();
            Vec::new()
        }),
    UiUserAction::new(UiActionId::Keyswitch, ActionTitle::KEYSWITCH, &[UiKeyChord::K])
        .when(on_piano_roll)
        .keyed_when(is_on_roll)
        .doing(|window, _| {
            window.pick_keyswitches_on_roll();
            Vec::new()
        }),
    UiUserAction::new(UiActionId::Grab, ActionTitle::GRAB, &[UiKeyChord::G])
        .when(on_piano_roll)
        .keyed_when(is_on_roll)
        .doing(|window, _| on_roll(window, RollAct::Grab)),
    UiUserAction::new(UiActionId::Split, ActionTitle::SPLIT, &[UiKeyChord::X])
        .when(on_piano_roll)
        .keyed_when(is_on_roll)
        .doing(|window, _| on_roll(window, RollAct::Split)),
    UiUserAction::new(UiActionId::SharpOrFlat, ActionTitle::SHARP_OR_FLAT, &[UiKeyChord::PERIOD])
        .when(on_piano_roll)
        .keyed_when(is_on_roll)
        .doing(|window, _| on_roll(window, RollAct::SharpOrFlat)),
    UiUserAction::new(UiActionId::EntrySize, ActionTitle::ENTRY_SIZE, &[UiKeyChord::E])
        .when(on_piano_roll)
        .keyed_when(is_on_roll)
        .doing(|window, _| {
            window.ask_entry_size();
            Vec::new()
        }),
    UiUserAction::new(
        UiActionId::Adjust,
        ActionTitle::ADJUST,
        &[UiKeyChord::LEFT_BRACKET, UiKeyChord::RIGHT_BRACKET],
    )
    .when(on_piano_roll)
    .keyed_when(is_on_roll)
    .doing(|window, key| match key {
        Some(&UiKeyChord::LEFT_BRACKET) => on_roll(window, RollAct::Shorter),
        Some(&UiKeyChord::RIGHT_BRACKET) => on_roll(window, RollAct::Longer),
        _ => Vec::new(),
    }),
    UiUserAction::new(UiActionId::HearVoice, ActionTitle::HEAR_VOICE, &[UiKeyChord::H])
        .when(on_kit_grid)
        .keyed_when(is_on_kit)
        .doing(|window, _| {
            window.hear_voice();
            Vec::new()
        }),
    UiUserAction::new(UiActionId::OpenInstrument, ActionTitle::INSTRUMENT, &[UiKeyChord::I])
        .when(|window| applies_if(window.has_kit_instrument()))
        .keyed_when(is_on_kit)
        .doing(|window, _| {
            window.open_kit_instrument();
            Vec::new()
        }),
];

/// An act of the piano roll where its cursor is.
fn on_roll(window: &mut UiWindow, act: RollAct) -> Vec<UiEngineRequest> {
    window.act_on_roll(act);
    Vec::new()
}

/// Whether a pattern's tab is shown, whose own keys reach its actions there alone.
fn is_on_grid(window: &UiWindow) -> bool {
    window.pattern_tab() == Some(UiPatternTab::Grid)
}

fn is_on_roll(window: &UiWindow) -> bool {
    window.pattern_tab() == Some(UiPatternTab::Roll)
}

fn is_on_kit(window: &UiWindow) -> bool {
    window.pattern_tab() == Some(UiPatternTab::Kit)
}

/// Where an action of a kit's grid applies: on the Kit tab, greyed on the others.
fn on_kit_grid(window: &UiWindow) -> UiActionStanding {
    applies_if(window.pattern_tab() == Some(UiPatternTab::Kit))
}

/// Where an action of the piano roll alone applies: on the Roll tab, greyed on the others.
fn on_piano_roll(window: &UiWindow) -> UiActionStanding {
    applies_if(window.pattern_tab() == Some(UiPatternTab::Roll))
}
